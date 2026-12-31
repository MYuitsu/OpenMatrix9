// SPDX-License-Identifier: LGPL-2.1-or-later
// Owned geometry and selected retained current-state SDK adapters.
// Run only under the lamynus-native-owner process/job policy. Rust owns action/unit/
// identity policy and publication. No plugins, macros or C++ safety claim.
#include <opennurbs.h>
#include <json.hpp>
#include <algorithm>
#include <array>
#include <cmath>
#include <bit>
#include <cstdint>
#include <filesystem>
#include <fstream>
#include <functional>
#include <iostream>
#include <limits>
#include <map>
#include <memory>
#include <set>
#include <stdexcept>
#include <string>
#include <vector>
#include <fcntl.h>
#include <sys/stat.h>
#ifdef _WIN32
#include <io.h>
#include <share.h>
#include <bcrypt.h>
#ifdef LAMYNUS_NATIVE_MEMORY_PROFILE
#include <psapi.h>
#endif
#elif defined(__APPLE__)
#include <CommonCrypto/CommonDigest.h>
#elif defined(__linux__)
#include <openssl/evp.h>
#endif
#ifndef _WIN32
#include <sys/file.h>
#include <unistd.h>
#endif

namespace {
using J = nlohmann::json;
constexpr size_t max_depth = 32, max_packet_nodes = 4000000, max_inventory_nodes = 4000000, max_array = 65536, max_records = 4096;
// Retained merge keeps its tighter legacy bound.
constexpr size_t max_retained_nodes = 262144;
constexpr size_t max_nodes = max_retained_nodes;
// The geometry-only reader has separate, hard upper bounds. Strict inventory
// and retained archive writing continue to use the smaller legacy limits.
constexpr size_t projection_file_limit = 128 * 1024 * 1024;
constexpr size_t projection_output_limit = 256 * 1024 * 1024;
constexpr size_t projection_mesh_limit = 1'000'000;
constexpr uintmax_t max_packet_bytes = 16 * 1024 * 1024, max_archive_bytes = 64 * 1024 * 1024;
constexpr const char* default_layer = "ffffffff-ffff-4fff-8fff-ffffffffffff";
std::string operation_record = "arguments";
void require(bool yes, const char* message) { if (!yes) throw std::runtime_error(message); }
#if defined(LAMYNUS_NATIVE_MEMORY_PROFILE) && defined(_WIN32)
void memory_sample(const char* stage) {
  PROCESS_MEMORY_COUNTERS_EX counters{}; counters.cb = sizeof(counters);
  if (GetProcessMemoryInfo(GetCurrentProcess(), reinterpret_cast<PROCESS_MEMORY_COUNTERS*>(&counters), sizeof(counters)))
    std::cerr << "LAMYNUS_MEMORY stage=" << stage << " private=" << counters.PrivateUsage
              << " peak_commit=" << counters.PeakPagefileUsage << " working_set=" << counters.WorkingSetSize << '\n';
}
#else
void memory_sample(const char*) {}
#endif
struct Library { Library() { ON::Begin(); } ~Library() { ON::End(); } };
int64_t held_file_size(FILE* file) {
#ifdef _WIN32
  return _filelengthi64(_fileno(file));
#else
  struct stat info{};
  return fstat(fileno(file), &info) == 0 && S_ISREG(info.st_mode) ? info.st_size : -1;
#endif
}
int sync_file(FILE* file) {
#ifdef _WIN32
  return _commit(_fileno(file));
#else
  return fsync(fileno(file));
#endif
}
struct File {
  FILE* value=nullptr;
  explicit File(const std::filesystem::path& p,bool deny_writes=false) {
#ifdef _WIN32
    if(deny_writes) { int fd=-1; require(_wsopen_s(&fd,p.c_str(),_O_RDONLY|_O_BINARY,_SH_DENYWR,_S_IREAD)==0,"open held native archive"); value=_fdopen(fd,"rb"); if(!value)_close(fd); }
    else value=ON::OpenFile(p.c_str(),L"rb");
#else
    const int fd = open(p.c_str(), O_RDONLY | O_CLOEXEC | O_NOFOLLOW | O_NONBLOCK);
    require(fd >= 0, "open native archive");
    struct stat info{};
    if (fstat(fd, &info) == 0 && S_ISREG(info.st_mode)
        && (!deny_writes || flock(fd, LOCK_SH | LOCK_NB) == 0))
      value = fdopen(fd, "rb");
    if (!value) close(fd);
#endif
    require(value,"open native archive");
  }
  ~File() { if(value)ON::CloseFile(value); }
  File(const File&)=delete;
  File& operator=(const File&)=delete;
};
struct PrivateFile {
  std::filesystem::path path;
  FILE* value=nullptr;
  bool complete=false;
  explicit PrivateFile(const std::filesystem::path& p) : path(p) {
#ifdef _WIN32
    int fd=-1;
    require(_wsopen_s(&fd,p.c_str(),_O_WRONLY|_O_CREAT|_O_EXCL|_O_BINARY,_SH_DENYRW,_S_IREAD|_S_IWRITE)==0,"exclusive private output creation");
    value=_fdopen(fd,"wb");
    if (!value) _close(fd);
#else
    const int fd = open(p.c_str(), O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC | O_NOFOLLOW, 0600);
    require(fd >= 0, "exclusive private output creation");
    value = fdopen(fd, "wb");
    if (!value) close(fd);
#endif
    if (!value) {
      std::error_code ignored;
      std::filesystem::remove(path, ignored);
      throw std::runtime_error("private output stream");
    }
  }
  ~PrivateFile() { if(value)std::fclose(value); if(!complete) { std::error_code ignored; std::filesystem::remove(path,ignored); } }
  PrivateFile(const PrivateFile&)=delete;
  PrivateFile& operator=(const PrivateFile&)=delete;
};

// A first SAX pass bounds the JSON tree before a DOM or native geometry exists.
// The enclosing file-byte limit bounds the parser's token buffer too.
struct Preflight : nlohmann::json_sax<J> {
  struct Frame { bool object; size_t count = 0; std::set<std::string> keys; };
  std::vector<Frame> frames;
  size_t nodes = 0;
  bool node() {
    require(++nodes <= max_packet_nodes, "packet node budget");
    if (!frames.empty()) require(++frames.back().count <= max_array, "packet container budget");
    return true;
  }
  bool null() override { return node(); }
  bool boolean(bool) override { return node(); }
  bool number_integer(number_integer_t) override { return node(); }
  bool number_unsigned(number_unsigned_t) override { return node(); }
  bool number_float(number_float_t value, const string_t&) override { require(std::isfinite(value), "nonfinite JSON number"); return node(); }
  bool string(string_t& value) override { require(value.size() <= 4096 && value.find('\0') == std::string::npos, "packet string budget/NUL"); return node(); }
  bool binary(binary_t&) override { throw std::runtime_error("binary JSON unsupported"); }
  bool start_object(size_t) override { node(); require(frames.size() < max_depth, "packet depth budget"); frames.push_back({true,0,{}}); return true; }
  bool key(string_t& value) override {
    require(value.size() <= 4096 && value.find('\0') == std::string::npos, "packet key budget/NUL");
    require(!frames.empty() && frames.back().object && frames.back().keys.insert(value).second, "duplicate JSON key"); return true;
  }
  bool end_object() override { frames.pop_back(); return true; }
  bool start_array(size_t) override { node(); require(frames.size() < max_depth, "packet depth budget"); frames.push_back({false,0,{}}); return true; }
  bool end_array() override { frames.pop_back(); return true; }
  bool parse_error(size_t, const std::string&, const nlohmann::detail::exception&) override { throw std::runtime_error("invalid/trailing JSON bytes"); }
};
class PacketStreamBuf : public std::streambuf {
  FILE* file_;
  std::array<char, 64 * 1024> buffer_{};
protected:
  int_type underflow() override {
    if (gptr() && gptr() < egptr()) return traits_type::to_int_type(*gptr());
    const auto count = std::fread(buffer_.data(), 1, buffer_.size(), file_);
    if (count == 0) return traits_type::eof();
    setg(buffer_.data(), buffer_.data(), buffer_.data() + count);
    return traits_type::to_int_type(*gptr());
  }
public:
  explicit PacketStreamBuf(FILE* file) : file_(file) { setg(buffer_.data(), buffer_.data(), buffer_.data()); }
};
J packet(const std::filesystem::path& path) {
  // Hold one read handle that denies concurrent writers for both passes.
  // Parsing from FILE* avoids keeping a full packet string alongside the DOM.
  File input(path, true);
  const auto size = held_file_size(input.value);
  require(size > 0 && static_cast<uintmax_t>(size) <= max_packet_bytes, "packet byte budget");
  memory_sample("packet_open");
  {
    PacketStreamBuf buffer(input.value); std::istream stream(&buffer);
    Preflight guard; require(J::sax_parse(stream, &guard), "packet preflight");
    require(!std::ferror(input.value), "packet read error");
  }
  memory_sample("preflight_done");
  require(std::fseek(input.value, 0, SEEK_SET) == 0, "rewind packet");
  PacketStreamBuf buffer(input.value); std::istream stream(&buffer);
  J result = J::parse(stream);
  require(!std::ferror(input.value), "packet read error");
  memory_sample("dom_ready");
  require(held_file_size(input.value) == size, "packet changed while reading");
  return result;
}
void fields(const J& j, std::initializer_list<const char*> names) {
  require(j.is_object(), "expected record object");
  require(j.size()==names.size(), "missing/unknown record fields");
  for (auto name : names) require(j.contains(name), "missing/unknown record fields");
}
void array(const J& j, size_t n) { require(j.is_array() && j.size() == n, "array shape"); }
double real(const J& j) { require(j.is_number(), "expected finite number"); const double v=j.get<double>(); require(std::isfinite(v), "nonfinite number"); return v; }
bool flag(const J& j) { require(j.is_boolean(), "expected boolean"); return j.get<bool>(); }
size_t count(const J& j, size_t cap=max_array) {
  require(j.is_number_unsigned() || (j.is_number_integer() && j.get<int64_t>() >= 0), "expected unsigned integer");
  const auto n=j.get<uint64_t>(); require(n<=cap, "integer count budget"); return static_cast<size_t>(n);
}
void revision(const J& j) { require((j.is_number_unsigned() && j.get<uint64_t>()>0) || (j.type()==J::value_t::number_integer && j.get<int64_t>()>0), "invalid revision"); }
std::string text(const J& j) {
  require(j.is_string(), "expected string"); auto s=j.get<std::string>(); require(s.size()<=4096 && s.find('\0')==std::string::npos, "name budget/NUL"); return s;
}
ON_UUID uuid(const J& j) {
  const auto s=text(j); require(s.size()==36, "UUID format");
  for (size_t i=0;i<s.size();++i) {
    if (i==8||i==13||i==18||i==23) require(s[i]=='-', "UUID separators");
    else require((s[i]>='0'&&s[i]<='9')||(s[i]>='a'&&s[i]<='f'), "UUID canonical lowercase hex");
  }
  const auto id=ON_UuidFromString(s.c_str()); require(!ON_UuidIsNil(id), "nil UUID"); return id;
}
std::string id_string(ON_UUID id) { char buffer[37]{}; ON_UuidToString(id, buffer); return buffer; }
J nullable_id(ON_UUID id) { return ON_UuidIsNil(id) ? J(nullptr) : J(id_string(id)); }
std::string native_text(const ON_wString& s) { ON_String utf8(s); return std::string(utf8.Array()?utf8.Array():""); }
std::string hex_encode(const void* data,size_t size) {
  static const char digits[]="0123456789abcdef";
  const auto* bytes=static_cast<const unsigned char*>(data);
  std::string out; out.resize(size*2);
  for(size_t i=0;i<size;++i) { out[2*i]=digits[bytes[i]>>4]; out[2*i+1]=digits[bytes[i]&15]; }
  return out;
}
std::vector<unsigned char> hex_decode(const std::string& text) {
  require(text.size()%2==0 && text.size()<=2*max_archive_bytes,"native BRep hex length");
  auto nibble=[](char c)->int { if(c>='0'&&c<='9')return c-'0'; if(c>='a'&&c<='f')return c-'a'+10; if(c>='A'&&c<='F')return c-'A'+10; return -1; };
  std::vector<unsigned char> out(text.size()/2);
  for(size_t i=0;i<out.size();++i) { const int hi=nibble(text[2*i]),lo=nibble(text[2*i+1]); require(hi>=0&&lo>=0,"native BRep hex alphabet"); out[i]=static_cast<unsigned char>((hi<<4)|lo); }
  return out;
}
ON_4dPoint exact_homogeneous(const ON_3dPoint& p,double w) {
  require(std::isfinite(w)&&w>0,"positive rational weight");
  // ON stores rational CVs in homogeneous form. The Euclidean read-back can
  // differ by at most one ULP; no shape approximation is introduced.
  return ON_4dPoint(p.x*w,p.y*w,p.z*w,w);
}
ON_3dPoint point(const J& j) { array(j,3); ON_3dPoint p(real(j[0]),real(j[1]),real(j[2])); require(p.IsValid(), "invalid point"); return p; }
J point_json(const ON_3dPoint& p) { require(p.IsValid(), "nonfinite native point"); return J::array({p.x,p.y,p.z}); }
J vector_json(const ON_3dVector& p) { require(p.IsValid(), "nonfinite native vector"); return J::array({p.x,p.y,p.z}); }
ON_Interval domain(const J& j) { array(j,2); ON_Interval d(real(j[0]),real(j[1])); require(d.IsIncreasing() && std::isfinite(d.Length()), "parameter domain"); return d; }
J interval_json(const ON_Interval& d) { require(d.IsIncreasing(), "invalid native domain"); return J::array({d[0],d[1]}); }
ON_Xform matrix(const J& j) {
  array(j,4); ON_Xform x;
  for (int i=0;i<4;++i) { array(j[i],4); for (int k=0;k<4;++k) x[i][k]=real(j[i][k]); }
  require(x[3][0]==0 && x[3][1]==0 && x[3][2]==0 && x[3][3]==1, "affine last row");
  const double det=x.Determinant(); require(std::isfinite(det) && det!=0, "singular affine matrix"); return x;
}
J matrix_json(const ON_Xform& x) { J rows=J::array(); for(int i=0;i<4;++i) rows.push_back(J::array({x[i][0],x[i][1],x[i][2],x[i][3]})); (void)matrix(rows); return rows; }
ON_Color color(const J& j) { array(j,4); return ON_Color(static_cast<int>(count(j[0],255)),static_cast<int>(count(j[1],255)),static_cast<int>(count(j[2],255)),255-static_cast<int>(count(j[3],255))); }
J color_json(ON_Color c) { return J::array({c.Red(),c.Green(),c.Blue(),255-c.Alpha()}); }
ON::LengthUnitSystem unit(const J& j) {
  const auto s=text(j);
  if(s=="Millimeter") return ON::LengthUnitSystem::Millimeters;
  if(s=="Centimeter") return ON::LengthUnitSystem::Centimeters;
  if(s=="Meter") return ON::LengthUnitSystem::Meters;
  if(s=="Inch") return ON::LengthUnitSystem::Inches;
  if(s=="Foot") return ON::LengthUnitSystem::Feet;
  if(s=="Micrometer") return ON::LengthUnitSystem::Microns;
  throw std::runtime_error("unsupported unit");
}
std::string unit_string(ON::LengthUnitSystem u) {
  switch(u) {
    case ON::LengthUnitSystem::Millimeters:return "Millimeter";
    case ON::LengthUnitSystem::Centimeters:return "Centimeter";
    case ON::LengthUnitSystem::Meters:return "Meter";
    case ON::LengthUnitSystem::Inches:return "Inch";
    case ON::LengthUnitSystem::Feet:return "Foot";
    case ON::LengthUnitSystem::Microns:return "Micrometer";
    default:return "UnsupportedNativeUnit:"+std::to_string(static_cast<unsigned>(u));
  }
}

void axis(size_t degree,size_t n,const J& knots,const J& dom,bool allow_periodic_outer=false) {
  require(degree>=1 && degree<=16 && n>degree && n<=max_array, "NURBS degree/pole count");
  array(knots,n+degree+1); const auto d=domain(dom); size_t run=1;
  require(allow_periodic_outer || (real(knots[0])==real(knots[1]) && real(knots[knots.size()-1])==real(knots[knots.size()-2])), "unsupported noncanonical expanded outer knots");
  for(size_t i=0;i<knots.size();++i) {
    const double v=real(knots[i]);
    if(i) { const double prev=real(knots[i-1]); require(prev<=v,"NURBS sorted knots"); run=prev==v?run+1:1; require(run<=degree+1,"NURBS knot multiplicity"); }
  }
  // Trimming a strict subdomain changes native CV/knot structure. Until that
  // conversion is independently accepted, refuse it instead of reparameterizing.
  require(d[0]==real(knots[degree]) && d[1]==real(knots[n]), "unsupported trimmed NURBS domain");
}
void poles(const J& p,const J& w) {
  require(p.is_array() && !p.empty() && p.size()<=max_array,"pole array budget"); array(w,p.size());
  for(size_t i=0;i<p.size();++i) { (void)point(p[i]); require(real(w[i])>0,"positive rational weight required"); }
}
void nurbs_curve_validate(const J& j) {
  fields(j,{"degree","poles","weights","knots","domain","periodic","reversed","seam"});
  poles(j["poles"],j["weights"]); axis(count(j["degree"],16),j["poles"].size(),j["knots"],j["domain"],flag(j["periodic"]));
  (void)flag(j["periodic"]); require(!flag(j["reversed"]),"unsupported reversed curve metadata"); require(j["seam"].is_null(),"unsupported curve seam metadata");
}
bool periodic_outer_consistent(const J& knots,size_t degree,size_t poles,const J& d) {
  if(poles<=2*degree) return false;
  const double span=real(d[1])-real(d[0]);
  const double first=real(knots[poles-degree])-span;
  const double last=real(knots[2*degree])+span;
  const auto matches=[&](double a,double b) {
    const double rounding=2*std::numeric_limits<double>::epsilon()*std::max({std::abs(a),std::abs(b),std::abs(span)});
    return std::isfinite(a)&&std::isfinite(b)&&rounding<=std::abs(span)*1e-5&&std::abs(a-b)<=std::abs(span)*1e-12+rounding;
  };
  return matches(real(knots[0]),first)&&matches(real(knots.back()),last);
}
std::unique_ptr<ON_NurbsCurve> short_line_curve(const ON_3dPoint& a,const ON_3dPoint& b,const ON_Interval& d) {
  auto n=std::make_unique<ON_NurbsCurve>(3,false,2,2);
  require(a!=b && n->SetCV(0,a)&&n->SetCV(1,b)&&n->SetKnot(0,d[0])&&n->SetKnot(1,d[1])&&n->IsValid(),"short line NURBS validity");
  require(n->SetUserString(L"org.lamynus.short_line.v1",L"1"),"short line metadata");return n;
}
std::unique_ptr<ON_Curve> curve(const J& j,size_t depth=0) {
  require(depth<=max_depth && j.is_object() && j.size()==1,"curve variant/depth");
  const auto& name=j.begin().key(); const auto& v=j.begin().value();
  if(name=="Line") {
    fields(v,{"start","end","domain"}); const auto a=point(v["start"]),b=point(v["end"]); require(a!=b,"degenerate line"); const auto d=domain(v["domain"]);
    auto c=std::make_unique<ON_LineCurve>(a,b); require(c->SetDomain(d[0],d[1]),"line domain");
    if(c->IsValid())return c;
    // openNURBS rejects distinct endpoints below its coincidence threshold.
    // A degree-one NURBS keeps the exact linear parameterization in 3DM.
    return short_line_curve(a,b,d);
  }
  if(name=="Circle") {
    if(v.contains("angle_domain"))fields(v,{"center","x","y","radius","domain","angle_domain"});
    else fields(v,{"center","x","y","radius","domain"});
    const auto origin=point(v["center"]); const auto xp=point(v["x"]),yp=point(v["y"]);
    const ON_3dVector x(xp.x,xp.y,xp.z),y(yp.x,yp.y,yp.z); require(std::abs(x*x-1)<=1e-12 && std::abs(y*y-1)<=1e-12 && std::abs(x*y)<=1e-12,"circle orthonormal frame");
    const double r=real(v["radius"]); require(r>0,"positive circle radius"); const auto d=domain(v["domain"]);
    // Missing/null means legacy native-radians evaluation, not a canonical
    // circle reparameterized into an unrelated parameter interval.
    const auto angles=v.contains("angle_domain")&&!v["angle_domain"].is_null()?domain(v["angle_domain"]):d;
    require(angles.Length()>0 && angles.Length()<=2*ON_PI,"Circle angular span");
    const double rate=angles.Length()/d.Length(); require(std::isfinite(rate)&&rate>0,"circle angular parameter scale");
    const ON_Plane plane(origin,x,y); require(plane.IsValid(),"circle plane");
    const ON_Arc arc(ON_Circle(plane,r),angles); require(arc.IsValid()&&arc.DomainRadians()==angles,"circle angular interval preservation");
    auto c=std::make_unique<ON_ArcCurve>(arc,d[0],d[1]); require(c->IsValid()&&c->Domain()==d,"circle parameter domain preservation"); return c;
  }
  if(name=="Nurbs") {
    nurbs_curve_validate(v); const int degree=static_cast<int>(count(v["degree"],16)),n=static_cast<int>(v["poles"].size());
    const bool rational=std::any_of(v["weights"].begin(),v["weights"].end(),[](const J& w){return real(w)!=1;});
    auto c=std::make_unique<ON_NurbsCurve>(3,rational,degree+1,n);
    for(int i=0;i<n;++i) { const auto p=point(v["poles"][i]); const double w=real(v["weights"][i]); require(c->SetCV(i,exact_homogeneous(p,w)),"curve homogeneous pole"); }
    for(int i=0;i<c->KnotCount();++i) require(c->SetKnot(i,real(v["knots"][i+1])),"curve compact knot");
    require(c->IsValid(),"native NURBS curve validity"); require(c->IsPeriodic()==flag(v["periodic"]),"unsupported unmatched curve periodic metadata");
    if(flag(v["periodic"]) && (real(v["knots"][0])!=real(v["knots"][1]) || real(v["knots"].back())!=real(v["knots"][v["knots"].size()-2]))) {
      require(periodic_outer_consistent(v["knots"],degree,n,v["domain"]),"unsupported nonperiodic expanded outer knots");
      const auto extra=J::array({v["knots"][0],v["knots"].back()}).dump();
      const ON_wString value(extra.c_str());
      require(c->SetUserString(L"org.lamynus.periodic_outer_knots.v1",value.Array()),"periodic outer knot metadata");
    }
    return c;
  }
  if(name=="Polycurve") {
    fields(v,{"segments","reversed"}); require(!flag(v["reversed"]),"unsupported reversed polycurve metadata");
    const auto& seg=v["segments"]; require(seg.is_array() && !seg.empty() && seg.size()<=max_records,"polycurve segment budget");
    // Preserve the normalized local segment domains used by this polyline projection.
    // Other domains need a polycurve so the independent curve domains survive.
    bool all_lines=true;
    for(const auto& item:seg) { all_lines = all_lines && item.is_object() && item.size()==1 && item.contains("Line") && item["Line"].contains("domain") && item["Line"]["domain"]==J::array({0.0,1.0}); }
    if(all_lines) {
      ON_3dPointArray points;
      ON_3dPoint previous;
      for(size_t i=0;i<seg.size();++i) {
        const auto& line=seg[i]["Line"]; fields(line,{"start","end","domain"});
        const auto a=point(line["start"]), b=point(line["end"]);
        if(i==0) { points.Append(a); } else { require(previous.DistanceTo(a)<=1e-12,"disconnected polyline segments"); }
        points.Append(b); previous=b;
      }
      require(points.Count()>=2,"polyline point count");
      auto c=std::make_unique<ON_PolylineCurve>(points); if(c->IsValid())return c;
    }
    auto c=std::make_unique<ON_PolyCurve>();
    for(const auto& item:seg) {
      auto original=curve(item,depth+1);
      if(c->Count()) {
        require(c->PointAtEnd().DistanceTo(original->PointAtStart())<=1e-12,"disconnected polycurve segments");
      }
      // Append chooses parent intervals from each child's domain. Give it a
      // temporary unit-domain copy, then restore the exact child representation.
      // This is linear in segment count and never reparameterizes the source.
      auto child=std::unique_ptr<ON_Curve>(original->DuplicateCurve());require(bool(child),"polycurve child copy");
      const double start=static_cast<double>(c->Count());
      require(child->SetDomain(start,start+1.),"polycurve temporary child domain");
      auto* appended=child.get();require(c->Append(appended),"polycurve append");child.release();
      require(appended->CopyFrom(original.get()),"polycurve restore child");
    }
    // Lamynus's polycurve fraction assigns an equal interval to each segment.
    // ON_PolyCurve stores that parent mapping independently of child domains.
    require(c->IsValid(),"native polycurve validity"); return c;
  }
  throw std::runtime_error("unsupported curve variant");
}
void circle_transform_admission(const ON_Curve& c,const ON_Xform& x,size_t depth=0) {
  require(depth<=max_depth,"curve transform depth");
  if(const auto* a=ON_ArcCurve::Cast(&c)) {
    const ON_3dVector u=x*a->m_arc.plane.xaxis,v=x*a->m_arc.plane.yaxis;
    const double uu=u*u,vv=v*v;
    require(std::isfinite(uu)&&std::isfinite(vv)&&uu>0&&std::abs(uu-vv)<=1e-12*std::max(uu,vv)&&std::abs(u*v)<=1e-12*std::max(uu,vv),"unsupported nonuniform analytic circle parameter conversion");
  }
  if(const auto* p=ON_PolyCurve::Cast(&c)) for(int i=0;i<p->Count();++i) circle_transform_admission(*p->SegmentCurve(i),x,depth+1);
}
std::unique_ptr<ON_Geometry> geometry(const J& j,const ON_Xform& placement,const std::map<std::string,ON_BoundingBox>& boxes) {
  require(j.is_object() && j.size()==1,"geometry variant"); const auto name=j.begin().key(); const auto& v=j.begin().value();
  std::unique_ptr<ON_Geometry> g;
  if(name=="Point") g=std::make_unique<ON_Point>(point(v));
  else if(name=="Curve") { auto c=curve(v); circle_transform_admission(*c,placement); g=std::move(c); }
  else if(name=="Surface") {
    fields(v,{"degree","size","poles","weights","knots","domain","periodic","reversed"}); array(v["degree"],2); array(v["size"],2); array(v["knots"],2); array(v["domain"],2); array(v["periodic"],2);
    const size_t nu=count(v["size"][0]),nv=count(v["size"][1]); require(nu>0&&nv>0&&nu<=max_array/nv,"surface grid budget"); poles(v["poles"],v["weights"]); require(v["poles"].size()==nu*nv,"surface U-major pole grid");
    const int du=static_cast<int>(count(v["degree"][0],16)),dv=static_cast<int>(count(v["degree"][1],16)); axis(du,nu,v["knots"][0],v["domain"][0]); axis(dv,nv,v["knots"][1],v["domain"][1]); require(!flag(v["reversed"]),"unsupported reversed surface metadata");
    const bool rational=std::any_of(v["weights"].begin(),v["weights"].end(),[](const J& w){return real(w)!=1;});
    auto s=std::make_unique<ON_NurbsSurface>(3,rational,du+1,dv+1,static_cast<int>(nu),static_cast<int>(nv));
    for(size_t u=0;u<nu;++u) for(size_t vindex=0;vindex<nv;++vindex) { const auto i=u*nv+vindex; const auto p=point(v["poles"][i]); const double w=real(v["weights"][i]); require(s->SetCV(static_cast<int>(u),static_cast<int>(vindex),exact_homogeneous(p,w)),"surface homogeneous pole"); }
    for(int dir=0;dir<2;++dir) { for(int i=0;i<s->KnotCount(dir);++i) require(s->SetKnot(dir,i,real(v["knots"][dir][i+1])),"surface compact knot"); require(s->IsPeriodic(dir)==flag(v["periodic"][dir]),"unsupported unmatched surface periodic metadata"); }
    g=std::move(s);
  }
  else if(name=="Mesh"||name=="Cloud") {
    const bool mesh=name=="Mesh";
    if(mesh) {
      fields(v,{"vertices","faces","normals","colors","corner_uvs"});
      require(v["corner_uvs"].is_array() && v["corner_uvs"].empty(),"mesh corner UV export unsupported");
    } else fields(v,{"points","normals","colors","hidden"});
    const auto& points=v[mesh?"vertices":"points"]; const auto& normals=v["normals"]; const auto& colors=v["colors"];
    require(points.is_array() && !points.empty() && points.size()<=max_array,"point channel budget");
    require(normals.is_array() && (normals.empty()||normals.size()==points.size()),"normal channel count"); require(colors.is_array() && (colors.empty()||colors.size()==points.size()),"color channel count");
    if(mesh) {
      auto m=std::make_unique<ON_Mesh>();
      for(size_t i=0;i<points.size();++i) require(m->SetVertex(static_cast<int>(i),point(points[i])),"mesh double vertex");
      for(size_t i=0;i<normals.size();++i) { const auto p=point(normals[i]); const ON_3dVector n(p.x,p.y,p.z); require(n.Length()>0,"zero mesh normal"); require(m->SetVertexNormal(static_cast<int>(i),n),"mesh normal"); }
      for(const auto& c:colors) m->m_C.Append(color(c));
      const auto& faces=v["faces"]; require(faces.is_array() && !faces.empty() && faces.size()<=max_array,"mesh face budget");
      for(size_t i=0;i<faces.size();++i) { const auto& f=faces[i]; require(f.is_array()&&(f.size()==3||f.size()==4),"mesh polygon size"); std::set<size_t> unique; int index[4]{}; for(size_t k=0;k<f.size();++k) { const size_t n=count(f[k]); require(n<points.size() && unique.insert(n).second,"mesh face indices"); index[k]=static_cast<int>(n); }
        require(f.size()==3?m->SetTriangle(static_cast<int>(i),index[0],index[1],index[2]):m->SetQuad(static_cast<int>(i),index[0],index[1],index[2],index[3]),"mesh native face"); }
      g=std::move(m);
    } else {
      const auto& hidden=v["hidden"]; require(hidden.is_array() && (hidden.empty()||hidden.size()==points.size()),"cloud hidden count"); for(const auto& h:hidden) require(!flag(h),"unsupported runtime-only cloud hidden=true");
      auto c=std::make_unique<ON_PointCloud>(); for(const auto& p:points) c->AppendPoint(point(p)); for(const auto& n:normals) { const auto p=point(n); c->m_N.Append(ON_3dVector(p.x,p.y,p.z)); } for(const auto& col:colors) c->m_C.Append(color(col)); g=std::move(c);
    }
  }
  else if(name=="Hatch") {
    fields(v,{"display","loops","pattern","color"}); (void)v["color"];
    ON_Plane plane(ON_3dPoint(0,0,0),ON_3dVector(1,0,0),ON_3dVector(0,1,0)); ON_Hatch hatch; ON_SimpleArray<const ON_Curve*> boundaries; std::vector<std::unique_ptr<ON_PolylineCurve>> curves;
    const auto& loops=v["loops"]; require(loops.is_array()&&loops.size()<=max_records,"hatch loop budget");
    if(!loops.empty()) { for(const auto& loop:loops) { require(loop.is_array()&&loop.size()>=3,"hatch loop points"); ON_3dPointArray points; for(const auto& p:loop)points.Append(ON_3dPoint(point(p).x,point(p).y,0)); auto curve=std::make_unique<ON_PolylineCurve>(points); boundaries.Append(curve.get()); curves.push_back(std::move(curve)); } }
    else { auto mesh_geometry=geometry(J{{"Mesh",v["display"]}},ON_Xform::IdentityTransformation,boxes); auto* mesh=ON_Mesh::Cast(mesh_geometry.get()); require(mesh&&mesh->VertexCount()>=3,"hatch display mesh"); ON_3dPointArray fallback_points; for(int i=0;i<mesh->VertexCount();++i){const auto p=mesh->Vertex(i); fallback_points.Append(ON_3dPoint(p.x,p.y,0));} auto curve=std::make_unique<ON_PolylineCurve>(fallback_points); boundaries.Append(curve.get()); curves.push_back(std::move(curve)); }
    const auto pattern=text(v["pattern"]); int pattern_index=0; if(!pattern.empty()&&pattern[0]==static_cast<char>(35))pattern_index=std::atoi(pattern.c_str()+1);
    require(hatch.Create(plane,boundaries,pattern_index,0.0,1.0)&&hatch.IsValid(),"native hatch creation"); g=std::make_unique<ON_Hatch>(hatch);
  }
  else if(name=="NativeBrep") {
    fields(v,{"payload","crc"}); (void)v["crc"];
    require(v["payload"].is_array()&&!v["payload"].empty(),"native BRep payload chunks");
    std::vector<unsigned char> bytes;
    for(const auto& chunk:v["payload"]) {
      require(chunk.is_array()&&static_cast<size_t>(chunk.size())<=max_array,"native BRep payload chunk");
      bytes.reserve(bytes.size()+chunk.size());
      for(const auto& byte:chunk) bytes.push_back(static_cast<unsigned char>(count(byte,255)));
      require(bytes.size()<=max_archive_bytes,"native BRep payload bytes");
    }
    ON_Read3dmBufferArchive archive(bytes.size(),bytes.data(),true,50,ON::Version());
    ON_Object* object=nullptr; require(archive.ReadObject(&object)==1&&object,"native BRep payload read");
    std::unique_ptr<ON_Object> owner(object);
    const auto* brep=ON_Brep::Cast(object); require(brep&&brep->IsValid(),"native BRep payload type/validity");
    g=std::make_unique<ON_Brep>(*brep);
  }
  else if(name=="Instance") {
    const auto id=uuid(v); const auto found=boxes.find(id_string(id)); require(found!=boxes.end(),"missing/unordered definition dependency");
    auto i=std::make_unique<ON_InstanceRef>(); i->m_instance_definition_uuid=id; i->m_xform=placement; i->m_bbox=found->second; require(i->m_bbox.Transform(placement),"instance bounding transform"); require(i->IsValid(),"instance native validity"); return i;
  } else throw std::runtime_error("unsupported geometry variant");
  require(g && g->IsValid(),"native geometry validity");
  // Upstream ON_PointCloud::Transform transforms point positions but leaves
  // its normal channel unchanged. Transform that channel exactly once here.
  if(auto* cloud=ON_PointCloud::Cast(g.get()); cloud && cloud->m_N.Count()) {
    ON_Xform normal; require(placement.GetSurfaceNormalXform(normal)!=0,"cloud normal inverse transpose");
    for(int i=0;i<cloud->m_N.Count();++i) { auto n=normal*cloud->m_N[i]; require(n.IsValid() && n.Unitize(),"unsupported zero/nonfinite cloud normal"); cloud->m_N[i]=n; }
  }
  require(g->Transform(placement),"native world placement");
  if(!g->IsValid()) {
    const auto* line=ON_LineCurve::Cast(g.get());require(line,"native world placement");
    g=short_line_curve(line->PointAtStart(),line->PointAtEnd(),line->Domain());
  }
  // Keep the authored polygon indices and covector-normal convention. Native
  // mesh Transform adds an orientation sign for mirrored matrices; the owned
  // representation defines normals by inverse transpose alone.
  if(auto* mesh=ON_Mesh::Cast(g.get()); mesh && placement.Determinant()<0 && mesh->m_N.Count())mesh->FlipVertexNormals();
  return g;
}

struct Writer {
  ONX_Model model;
  std::map<std::string,int> layer_indices;
  std::map<std::string,int> group_indices;
  std::map<std::string,std::vector<int>> group_members;
  std::map<std::string,int> line_pattern_indices;
  std::map<std::string,int> material_indices;
  std::map<std::string,ON_BoundingBox> boxes;
  std::set<std::string> object_ids;
  size_t objects=0;
  bool default_needed=false;
  ON_3dmObjectAttributes attributes(const J& e,bool member) {
    fields(e,{"id","label","generation","geometry_revision","attributes_revision","geometry","placement","attributes"});
    const auto id=uuid(e["id"]); const auto key=id_string(id); require(object_ids.insert(key).second && ++objects<=max_records,"duplicate entity ID/object budget");
    operation_record="entity "+key; revision(e["generation"]); revision(e["geometry_revision"]); revision(e["attributes_revision"]);
    ON_3dmObjectAttributes a; a.m_uuid=id; const auto label=text(e["label"]);
    require(a.SetName(ON_wString(label.c_str()),false) && native_text(a.m_name)==label,"unsupported native entity name normalization");
    const auto& v=e["attributes"]; fields(v,{"layer","visible","selectable","locked","color","line_pattern","line_pattern_source","material","material_source","plot_color","plot_weight_mm","plot_color_source","plot_weight_source","display_order","space","viewport_id"}); require(flag(v["selectable"]),"unsupported independent selectable=false"); const bool locked=flag(v["locked"]),visible=flag(v["visible"]);
    require(!member||!locked,"unsupported locked instance-definition member"); require(!locked||visible,"unsupported independently hidden and locked entity");
    a.SetMode(member?ON::idef_object:locked?ON::locked_object:visible?ON::normal_object:ON::hidden_object); if(member)a.SetVisible(visible);
    const auto layer=v["layer"].is_null()?std::string(default_layer):id_string(uuid(v["layer"])); const auto found=layer_indices.find(layer); require(found!=layer_indices.end(),"missing entity layer"); a.m_layer_index=found->second;
    if(v["color"].is_null()) a.SetColorSource(ON::color_from_layer); else { a.m_color=color(v["color"]); a.SetColorSource(ON::color_from_object); }
    a.SetLinetypeSource(ON::ObjectLinetypeSource(static_cast<int>(v["line_pattern_source"].get<unsigned>())));
    if(!v["line_pattern"].is_null()) { const auto pattern_key=id_string(uuid(v["line_pattern"])); const auto pattern=line_pattern_indices.find(pattern_key); require(pattern!=line_pattern_indices.end(),"missing entity line pattern"); a.m_linetype_index=pattern->second; }
    a.SetMaterialSource(ON::ObjectMaterialSource(v["material_source"].is_null()?0:static_cast<int>(v["material_source"].get<unsigned>())));
    if(!v["material"].is_null()) { const auto material=material_indices.find(id_string(uuid(v["material"]))); require(material!=material_indices.end(),"missing entity material"); a.m_material_index=material->second; }
    if(!v["plot_color"].is_null()) a.m_plot_color=color(v["plot_color"]);
    a.SetPlotColorSource(ON::PlotColorSource(v["plot_color_source"].is_null()?0:static_cast<int>(v["plot_color_source"].get<unsigned>())));
    a.SetPlotWeightSource(ON::PlotWeightSource(v["plot_weight_source"].is_null()?0:static_cast<int>(v["plot_weight_source"].get<unsigned>())));
    if(!v["plot_weight_mm"].is_null()) a.m_plot_weight_mm=real(v["plot_weight_mm"]);
    a.m_display_order=v["display_order"].is_number_integer()?v["display_order"].get<int>():0;
    a.m_space=static_cast<ON::active_space>(v["space"].get<unsigned>());
    if(!v["viewport_id"].is_null()) a.m_viewport_id=uuid(v["viewport_id"]);
    const auto membership=group_members.find(key); if(membership!=group_members.end()) for(const int index:membership->second)a.AddToGroup(index);
    return a;
  }
  ON_BoundingBox add_entity(const J& e,bool member) {
    const auto a=attributes(e,member); auto g=geometry(e["geometry"],matrix(e["placement"]),boxes); const auto box=g->BoundingBox(); require(box.IsValid(),"native entity bounding box");
    require(!model.AddModelGeometryComponent(g.get(),&a,false).IsEmpty(),"native owned geometry component"); return box;
  }
  void add_definition(const std::string& id,J& definitions,std::set<std::string>& active,size_t depth) {
    require(depth<=max_depth,"definition depth budget"); if(boxes.contains(id)) return; require(active.insert(id).second,"definition cycle"); require(definitions.contains(id),"missing definition");
    auto& d=definitions[id]; operation_record="definition "+id; fields(d,{"id","label","revision","members"}); require(id_string(uuid(d["id"]))==id,"definition key mismatch"); revision(d["revision"]);
    auto& members=d["members"]; require(members.is_array() && !members.empty() && members.size()<=max_records,"empty/oversized definition members unsupported");
    for(const auto& m:members) if(m.contains("geometry") && m["geometry"].is_object() && m["geometry"].contains("Instance")) add_definition(id_string(uuid(m["geometry"]["Instance"])),definitions,active,depth+1);
    ON_BoundingBox box; ON_SimpleArray<ON_UUID> ids;
    for(auto& m:members) {
      box.Union(add_entity(m,true)); ids.Append(uuid(m["id"]));
      // Dependencies were traversed above; completed definitions are reused
      // through boxes/model, so this JSON geometry has no later reader.
      m["geometry"] = nullptr;
    }
    operation_record="definition "+id; const auto label=text(d["label"]); ON_InstanceDefinition def; require(def.SetId(uuid(d["id"])) && def.SetName(ON_wString(label.c_str())) && native_text(def.Name())==label,"unsupported native definition ID/name normalization"); def.SetUnitSystem(ON::LengthUnitSystem::Millimeters); def.SetInstanceGeometryIdList(ids); def.SetBoundingBox(box);
    require(def.IsValid() && !model.AddModelComponent(def,false).IsEmpty(),"native static instance definition"); boxes.emplace(id,box); active.erase(id);
  }
  J write(J& p,const std::filesystem::path& output) {
    fields(p,{"schema_version","mode","document"}); require(count(p["schema_version"],1)==1,"unsupported schema version"); require(text(p["mode"])=="geometry_only_current","unsupported export mode");
    auto& d=p["document"]; fields(d,{"id","name","page_unit","tolerance","current_layer","layer_order","layers","entities","definitions","groups","exchange"}); (void)uuid(d["id"]); (void)text(d["name"]);
    model.m_settings.m_ModelUnitsAndTolerances.m_unit_system=ON::LengthUnitSystem::Millimeters; model.m_settings.m_PageUnitsAndTolerances.m_unit_system=unit(d["page_unit"]); model.m_properties.m_Application.m_application_name=L"Lamynus standalone current geometry export";
    if(!d["tolerance"].is_null()) {
      const auto& t=d["tolerance"]; fields(t,{"absolute_mm","relative","angular_rad"});
      const double absolute=real(t["absolute_mm"]), relative=real(t["relative"]), angular=real(t["angular_rad"]);
      require(absolute>0. && relative>0. && relative<1. && angular>0. && angular<=ON_PI,"unrepresentable 3DM model tolerance");
      auto& units=model.m_settings.m_ModelUnitsAndTolerances;
      units.m_absolute_tolerance=absolute; units.m_relative_tolerance=relative; units.m_angle_tolerance=angular;
    }
    const auto& layers=d["layers"]; const auto& order=d["layer_order"]; auto& entities=d["entities"]; auto& definitions=d["definitions"]; const auto& groups=d["groups"]; const auto& exchange=d["exchange"];
    require(layers.is_object() && layers.size()<=max_records && order.is_array() && order.size()==layers.size(),"layer table/order budget"); require(entities.is_object() && entities.size()<=max_records && definitions.is_object() && definitions.size()<=max_records,"object/definition table budget");
    require(groups.is_object() && groups.size()<=max_records,"group table budget"); fields(exchange,{"line_patterns","text_styles","materials","dim_styles","hatch_patterns","lights"}); const auto& line_patterns=exchange["line_patterns"]; require(line_patterns.is_object()&&line_patterns.size()<=max_records,"line pattern table budget"); const auto& text_styles=exchange["text_styles"]; require(text_styles.is_object()&&text_styles.size()<=max_records,"text style table budget"); const auto& materials=exchange["materials"]; require(materials.is_object()&&materials.size()<=max_records,"material table budget"); const auto& dim_styles=exchange["dim_styles"]; require(dim_styles.is_object()&&dim_styles.size()<=max_records,"dimension style table budget"); const auto& hatch_patterns=exchange["hatch_patterns"]; require(hatch_patterns.is_object()&&hatch_patterns.size()<=max_records,"hatch pattern table budget"); const auto& lights=exchange["lights"]; require(lights.is_object()&&lights.size()<=max_records,"light table budget");
    // Check longest occurrence depth before native masters are allocated.
    // Caching a completed master must not let a long chain of shared masters
    // bypass the depth budget when the input table is in child-first order.
    std::map<std::string,size_t> definition_heights; std::set<std::string> graph_active;
    std::function<size_t(const std::string&,size_t)> graph_height=[&](const std::string& id,size_t depth)->size_t {
      require(depth<=max_depth,"definition depth budget");
      if(definition_heights.contains(id)) { require(definition_heights.at(id)<=max_depth-depth,"definition cached depth budget"); return definition_heights.at(id); }
      require(definitions.contains(id)&&graph_active.insert(id).second,"missing definition/definition cycle"); operation_record="definition graph "+id;
      const auto& def=definitions[id]; fields(def,{"id","label","revision","members"}); require(id_string(uuid(def["id"]))==id,"definition key mismatch"); revision(def["revision"]); (void)text(def["label"]); const auto& members=def["members"]; require(members.is_array()&&!members.empty()&&members.size()<=max_records,"definition member budget");
      size_t height=0;
      for(const auto& member:members) {
        require(member.is_object()&&member.contains("geometry")&&member["geometry"].is_object()&&member["geometry"].size()==1,"definition member geometry variant");
        if(member["geometry"].contains("Instance"))height=std::max(height,graph_height(id_string(uuid(member["geometry"]["Instance"])),depth+1)+1);
      }
      require(height<=max_depth-depth,"definition longest depth budget"); graph_active.erase(id); definition_heights.emplace(id,height); return height;
    };
    for(const auto& [id,def]:definitions.items()) { (void)def; (void)uuid(J(id)); (void)graph_height(id,0); }
    std::set<std::string> layer_ids;
    for(const auto& id:order) { const auto key=id_string(uuid(id)); require(layer_ids.insert(key).second && layers.contains(key),"layer order/key"); }
    for(const auto& [key,l]:layers.items()) {
      require(key!=default_layer,"reserved native default layer UUID");
      operation_record="layer "+key; fields(l,{"id","name","parent","visible","selectable","locked","color","revision","line_pattern","line_pattern_source","material","plot_color","plot_weight_mm"}); require(id_string(uuid(l["id"]))==key,"layer key mismatch"); revision(l["revision"]); require(flag(l["selectable"]),"unsupported independent layer selectable=false");
      std::set<std::string> visited; const J* item=&l;
      while(!(*item)["parent"].is_null()) { const auto parent=id_string(uuid((*item)["parent"])); require(layers.contains(parent)&&visited.insert(parent).second&&visited.size()<=max_depth,"layer missing parent/cycle/depth"); item=&layers[parent]; }
    }
    auto scan_default=[&](const J& e){ require(e.is_object() && e.contains("attributes") && e["attributes"].is_object() && e["attributes"].contains("layer"),"entity attributes shape"); if(e["attributes"]["layer"].is_null()) default_needed=true; };
    for(const auto& e:entities) scan_default(e);
    for(const auto& def:definitions) { require(def.is_object()&&def.contains("members")&&def["members"].is_array(),"definition members shape"); for(const auto& e:def["members"]) scan_default(e); }
    default_needed|=layers.empty();
    for(const auto& [key,pattern]:line_patterns.items()) {
      operation_record="line pattern "+key; fields(pattern,{"id","name","segments"}); require(id_string(uuid(pattern["id"]))==key,"line pattern key mismatch");
      const auto name=text(pattern["name"]); ON_Linetype native; require(native.SetId(uuid(pattern["id"])) && native.SetName(ON_wString(name.c_str())) && native_text(native.Name())==name,"unsupported native line pattern ID/name normalization");
      const auto& segments=pattern["segments"]; require(segments.is_array()&&segments.size()<=max_records,"line pattern segment budget");
      for(const auto& segment:segments) { fields(segment,{"length_mm","segment_type"}); require(segment["segment_type"].is_number_unsigned(),"line pattern segment type"); const auto type=segment["segment_type"].get<unsigned>(); require(type==1||type==2,"line pattern segment type"); require(native.AppendSegment(ON_LinetypeSegment(real(segment["length_mm"]),static_cast<ON_LinetypeSegment::eSegType>(type)))>=0,"line pattern segment append"); }
      const auto ref=model.AddModelComponent(native,false); require(!ref.IsEmpty(),"native line pattern component/conflicting name"); line_pattern_indices.emplace(key,ref.ModelComponent()->Index());
    }
    for(const auto& [key,style]:text_styles.items()) {
      operation_record="text style "+key; fields(style,{"id","name"}); require(id_string(uuid(style["id"]))==key,"text style key mismatch");
      const auto name=text(style["name"]); ON_TextStyle native; require(native.SetId(uuid(style["id"])) && native.SetName(ON_wString(name.c_str())) && native_text(native.Name())==name,"unsupported native text style ID/name normalization"); native.SetFont(ON_Font::Default);
      const auto ref=model.AddModelComponent(native,false); require(!ref.IsEmpty(),"native text style component/conflicting name");
    }
    for(const auto& [key,material]:materials.items()) {
      operation_record="material "+key; fields(material,{"id","name","diffuse"}); require(id_string(uuid(material["id"]))==key,"material key mismatch");
      const auto name=text(material["name"]); ON_Material native; require(native.SetId(uuid(material["id"])) && native.SetName(ON_wString(name.c_str())) && native_text(native.Name())==name,"unsupported native material ID/name normalization");
      native.SetDiffuse(color(material["diffuse"])); const auto ref=model.AddModelComponent(native,false); require(!ref.IsEmpty(),"native material component/conflicting name"); material_indices.emplace(key,ref.ModelComponent()->Index());
    }
    for(const auto& [key,style]:dim_styles.items()) {
      operation_record="dimension style "+key; fields(style,{"id","name","text_height","length_resolution"}); require(id_string(uuid(style["id"]))==key,"dimension style key mismatch");
      const auto name=text(style["name"]); ON_DimStyle native; require(native.SetId(uuid(style["id"])) && native.SetName(ON_wString(name.c_str())) && native_text(native.Name())==name,"unsupported native dimension style ID/name normalization");
      native.SetTextHeight(real(style["text_height"])); native.SetLengthResolution(static_cast<int>(std::llround(real(style["length_resolution"]))));
      const auto ref=model.AddModelComponent(native,false); require(!ref.IsEmpty(),"native dimension style component/conflicting name");
    }
    for(const auto& [key,pattern]:hatch_patterns.items()) {
      operation_record="hatch pattern "+key; fields(pattern,{"id","name","fill_type","lines"}); require(id_string(uuid(pattern["id"]))==key,"hatch pattern key mismatch");
      const auto name=text(pattern["name"]); ON_HatchPattern native; require(native.SetId(uuid(pattern["id"])) && native.SetName(ON_wString(name.c_str())) && native_text(native.Name())==name,"unsupported native hatch pattern ID/name normalization");
      const auto fill=static_cast<unsigned>(pattern["fill_type"].get<unsigned>()); require(fill<=2,"hatch pattern fill type"); native.SetFillType(static_cast<ON_HatchPattern::HatchFillType>(fill));
      const auto& lines=pattern["lines"]; require(lines.is_array()&&lines.size()<=max_records,"hatch pattern line budget");
      for(const auto& line:lines) { fields(line,{"angle_radians","base","offset","dashes"}); ON_HatchLine hatch_line(real(line["angle_radians"])); const auto& base=line["base"]; const auto& offset=line["offset"]; require(base.is_array()&&base.size()==2&&offset.is_array()&&offset.size()==2,"hatch pattern line geometry"); hatch_line.SetBase(ON_2dPoint(real(base[0]),real(base[1]))); hatch_line.SetOffset(ON_2dVector(real(offset[0]),real(offset[1]))); ON_SimpleArray<double> dashes; for(const auto& dash:line["dashes"])dashes.Append(real(dash)); hatch_line.SetDashes(dashes); require(native.AddHatchLine(hatch_line)>=0,"hatch pattern line append"); }
      const auto ref=model.AddModelComponent(native,false); require(!ref.IsEmpty(),"native hatch pattern component/conflicting name");
    }
    if(hatch_patterns.empty()) { ON_HatchPattern solid; require(solid.SetName(L"Solid"),"native default hatch pattern name"); solid.SetFillType(ON_HatchPattern::HatchFillType::Solid); const auto ref=model.AddModelComponent(solid,false); require(!ref.IsEmpty(),"native default hatch pattern"); }
    for(const auto& id:order) {
      const auto key=text(id); const auto& l=layers[key]; operation_record="layer "+key; const auto name=text(l["name"]); ON_Layer native; require(native.SetId(uuid(l["id"])) && native.SetName(ON_wString(name.c_str())) && native_text(native.Name())==name,"unsupported native layer ID/name normalization");
      if(!l["parent"].is_null()) native.SetParentLayerId(uuid(l["parent"])); native.SetColor(color(l["color"])); native.SetVisible(flag(l["visible"])); native.SetLocked(flag(l["locked"]));
      if(!l["line_pattern"].is_null()) { const auto pattern=line_pattern_indices.find(id_string(uuid(l["line_pattern"]))); require(pattern!=line_pattern_indices.end(),"missing layer line pattern"); native.SetLinetypeIndex(pattern->second); }
      if(!l["material"].is_null()) { const auto material=material_indices.find(id_string(uuid(l["material"]))); require(material!=material_indices.end(),"missing layer material"); native.SetRenderMaterialIndex(material->second); }
      if(!l["plot_color"].is_null()) native.SetPlotColor(color(l["plot_color"]));
      if(!l["plot_weight_mm"].is_null()) native.SetPlotWeight(real(l["plot_weight_mm"]));
      const auto ref=model.AddModelComponent(native,false); require(!ref.IsEmpty(),"native layer component/conflicting name"); const auto* added=ON_Layer::Cast(ref.ModelComponent()); require(added,"native layer component type"); layer_indices.emplace(key,added->Index());
    }
    if(default_needed) { require(!layers.contains(default_layer),"reserved native default layer UUID"); ON_Layer l; require(l.SetId(ON_UuidFromString(default_layer))&&l.SetName(L"Default"),"default layer ID/name"); l.SetColor(ON_Color(0,0,0)); const auto ref=model.AddModelComponent(l,false); require(!ref.IsEmpty(),"native default layer name conflict"); layer_indices.emplace(default_layer,ref.ModelComponent()->Index()); }
    for(const auto& [key,group]:groups.items()) {
      operation_record="group "+key; fields(group,{"id","name","members"}); require(id_string(uuid(group["id"]))==key,"group key mismatch");
      const auto name=text(group["name"]); ON_Group native; require(native.SetId(uuid(group["id"])) && native.SetName(ON_wString(name.c_str())) && native_text(native.Name())==name,"unsupported native group ID/name normalization");
      const auto ref=model.AddModelComponent(native,false); require(!ref.IsEmpty(),"native group component/conflicting name"); const int index=ref.ModelComponent()->Index(); group_indices.emplace(key,index);
      const auto& members=group["members"]; require(members.is_array()&&members.size()<=max_records,"group member budget");
      for(const auto& member:members) { const auto member_key=id_string(uuid(member)); group_members[member_key].push_back(index); }
    }
    if(!d["current_layer"].is_null()) { const auto key=id_string(uuid(d["current_layer"])); require(layer_indices.contains(key),"missing current layer"); model.m_settings.SetCurrentLayerId(uuid(d["current_layer"])); model.m_settings.SetV5CurrentLayerIndex(layer_indices.at(key)); }
    else if(default_needed) { model.m_settings.SetCurrentLayerId(ON_UuidFromString(default_layer)); model.m_settings.SetV5CurrentLayerIndex(layer_indices.at(default_layer)); }
    else { const auto key=text(order[0]); model.m_settings.SetCurrentLayerId(uuid(order[0])); model.m_settings.SetV5CurrentLayerIndex(layer_indices.at(key)); }
    std::set<std::string> active;
    for(const auto& [key,def]:definitions.items()) { (void)def; (void)uuid(J(key)); add_definition(key,definitions,active,0); }
    for(auto& [key,e]:entities.items()) {
      require(e.contains("id")&&id_string(uuid(e["id"]))==key,"entity key mismatch");
      (void)add_entity(e,false);
      // The native model owns the converted geometry now. The remaining
      // root records no longer reference this JSON geometry value.
      e["geometry"] = nullptr;
    }
    memory_sample("native_model_ready");
    operation_record="write private archive"; require(!std::filesystem::exists(output),"output already exists; private unique destination required");
    // No output path is touched until the complete conversion succeeds. Failed
    // writes remove only the new private file; public atomic publish is Rust-owned.
    ON_wString log_text; ON_TextLog log(log_text);
    {
      PrivateFile file(output); ON_BinaryFile archive(ON::archive_mode::write3dm,file.value);
      require(model.Write(archive,5,&log),"native Rhino 5 writer"); require(std::fflush(file.value)==0,"flush private native archive"); file.complete=true;
    }
    memory_sample("archive_written");
    require(std::filesystem::file_size(output)>32,"native writer output size");
    J diagnostics=J::array(); if(default_needed) diagnostics.push_back("unlayered entities mapped to native default layer");
    if(!text_styles.empty()) diagnostics.push_back("text style table is retained-only; V5 text style export is not implemented");
    if(!lights.empty()) diagnostics.push_back("light table is retained-only; V5 ON_Light export is not implemented");
    if(d["current_layer"].is_null())diagnostics.push_back("current_layer=None mapped to native first/default layer");
    return J{{"schema_version",1},{"status","written"},{"objects",objects},{"definitions",definitions.size()},{"layers",layer_indices.size()},{"groups",group_indices.size()},{"line_patterns",line_pattern_indices.size()},{"text_styles",text_styles.size()},{"materials",materials.size()},{"dim_styles",dim_styles.size()},{"hatch_patterns",hatch_patterns.size()},{"lights",lights.size()},{"diagnostics",diagnostics}};
  }
};

J compact_knots(const ON_NurbsCurve& c) {
  const int n=c.KnotCount(); require(n>0&&static_cast<size_t>(n)<=max_array,"native knot budget"); J values=J::array(); values.push_back(c.Knot(0)); for(int i=0;i<n;++i) values.push_back(c.Knot(i)); values.push_back(c.Knot(n-1));
  ON_wString stored;
  if(c.GetUserString(L"org.lamynus.periodic_outer_knots.v1",stored)) {
    require(c.IsPeriodic(),"periodic outer knot metadata on nonperiodic curve");
    require(stored.Length()<=128,"periodic outer knot metadata budget");
    const auto extra=J::parse(native_text(stored),nullptr,false); require(!extra.is_discarded(),"invalid periodic outer knot metadata"); array(extra,2);
    const double first=real(extra[0]),last=real(extra[1]);
    require(first<=c.Knot(0) && last>=c.Knot(n-1),"periodic outer knot metadata ordering");
    values[0]=first;values[values.size()-1]=last;
    require(periodic_outer_consistent(values,c.Degree(),c.CVCount(),interval_json(c.Domain())),"stale periodic outer knot metadata");
  }
  return values;
}
bool owned_periodic_userdata_only(const ON_Object& value) {
  const auto* n=ON_NurbsCurve::Cast(&value);if(!n||!n->IsPeriodic())return false;
  const auto* data=value.FirstUserData();if(!data||data->Next()||!ON_UserStringList::Cast(data))return false;
  ON_ClassArray<ON_UserString> strings;if(value.GetUserStrings(strings)!=1||strings.Count()!=1||strings[0].m_key!=L"org.lamynus.periodic_outer_knots.v1")return false;
  try { (void)compact_knots(*n);return true; } catch(const std::runtime_error&) { return false; }
}
bool short_line_projection(const ON_NurbsCurve& n,ON_3dPoint& a,ON_3dPoint& b) {
  ON_wString marker;if(!n.GetUserString(L"org.lamynus.short_line.v1",marker))return false;
  require(marker==L"1" && n.IsValid() && n.Dimension()==3 && n.Degree()==1 && n.CVCount()==2 && !n.IsRational() && !n.IsPeriodic() && n.KnotCount()==2,"invalid short line metadata");
  require(n.GetCV(0,a)&&n.GetCV(1,b)&&a!=b,"invalid short line endpoints");return true;
}
bool owned_short_line_userdata_only(const ON_Object& value) {
  const auto* n=ON_NurbsCurve::Cast(&value);if(!n)return false;
  const auto* data=value.FirstUserData();if(!data||data->Next()||!ON_UserStringList::Cast(data))return false;
  ON_ClassArray<ON_UserString> strings;if(value.GetUserStrings(strings)!=1||strings.Count()!=1||strings[0].m_key!=L"org.lamynus.short_line.v1")return false;
  try { ON_3dPoint a,b;return short_line_projection(*n,a,b); } catch(const std::runtime_error&) { return false; }
}
bool owned_replaceable_userdata_only(const ON_Object& value) {
  return owned_periodic_userdata_only(value)||owned_short_line_userdata_only(value);
}
bool contains_periodic_outer_metadata(const ON_Curve& curve,size_t depth=0) {
  require(depth<=max_depth,"periodic metadata curve depth");
  if(const auto* n=ON_NurbsCurve::Cast(&curve)) { ON_wString value; return n->GetUserString(L"org.lamynus.periodic_outer_knots.v1",value); }
  if(const auto* p=ON_PolyCurve::Cast(&curve)) for(int i=0;i<p->Count();++i) {
    require(p->SegmentCurve(i),"null metadata polycurve segment");
    if(contains_periodic_outer_metadata(*p->SegmentCurve(i),depth+1)) return true;
  }
  return false;
}
bool contains_short_line_metadata(const ON_Curve& curve,size_t depth=0) {
  require(depth<=max_depth,"short line metadata curve depth");
  ON_wString value;if(curve.GetUserString(L"org.lamynus.short_line.v1",value))return true;
  if(const auto* p=ON_PolyCurve::Cast(&curve))for(int i=0;i<p->Count();++i) {
    require(p->SegmentCurve(i),"null short line polycurve segment");
    if(contains_short_line_metadata(*p->SegmentCurve(i),depth+1))return true;
  }
  return false;
}
J curve_inventory(const ON_Curve& c,size_t depth=0) {
  require(depth<=max_depth && c.IsValid(),"native curve validity/depth");
  if(const auto* line=ON_LineCurve::Cast(&c)) return J{{"Line",{{"start",point_json(line->PointAtStart())},{"end",point_json(line->PointAtEnd())},{"domain",interval_json(line->Domain())}}}};
  if(const auto* arc=ON_ArcCurve::Cast(&c)) {
    const auto angles=arc->m_arc.DomainRadians(),parameters=arc->Domain();
    // SDK IsCircle() admits near-full arcs by tolerance. Those endpoints and
    // derivatives must not be silently projected as an exact owned Circle.
    require(angles.Length()>0 && angles.Length()<=2*ON_PI,"Circle angular span");
    const double rate=angles.Length()/parameters.Length();
    require(std::isfinite(parameters.Length())&&std::isfinite(rate)&&rate>0,"unsupported native circle angular parameter scale");
    J circle{{"center",point_json(arc->m_arc.plane.origin)},{"x",vector_json(arc->m_arc.plane.xaxis)},{"y",vector_json(arc->m_arc.plane.yaxis)},{"radius",arc->m_arc.radius},{"domain",interval_json(parameters)}};
    if(angles.Length()!=2*ON_PI || angles!=parameters)circle["angle_domain"]=interval_json(angles);
    return J{{"Circle",std::move(circle)}};
  }
  if(const auto* poly=ON_PolylineCurve::Cast(&c)) {
    require(poly->PointCount()>=2 && static_cast<size_t>(poly->PointCount())<=max_records,"native polyline point budget");
    J segments=J::array();
    for(int i=0;i+1<poly->PointCount();++i) {
      const auto start=poly->m_pline[i],end=poly->m_pline[i+1];
      segments.push_back(J{{"Line",{{"start",point_json(start)},{"end",point_json(end)},{"domain",J::array({0.0,1.0})}}}});
    }
    return J{{"Polycurve",{{"segments",segments},{"reversed",false}}}};
  }
  if(const auto* n=ON_NurbsCurve::Cast(&c)) {
    ON_3dPoint a,b;
    if(short_line_projection(*n,a,b)) {
      return J{{"Line",{{"start",point_json(a)},{"end",point_json(b)},{"domain",interval_json(n->Domain())}}}};
    }
    require(n->Dimension()==3 && n->CVCount()>0 && static_cast<size_t>(n->CVCount())<=max_array,"native curve pole budget/dimension"); J p=J::array(),w=J::array();
    for(int i=0;i<n->CVCount();++i) { ON_3dPoint pt; require(n->GetCV(i,pt),"native rational Euclidean pole"); p.push_back(point_json(pt)); w.push_back(n->Weight(i)); }
    return J{{"Nurbs",{{"degree",n->Degree()},{"poles",p},{"weights",w},{"knots",compact_knots(*n)},{"domain",interval_json(n->Domain())},{"periodic",n->IsPeriodic()},{"reversed",false},{"seam",nullptr}}}};
  }
  if(const auto* poly=ON_PolyCurve::Cast(&c)) { require(poly->Count()>0&&static_cast<size_t>(poly->Count())<=max_records,"native polycurve budget"); J segments=J::array(); for(int i=0;i<poly->Count();++i) { require(poly->SegmentCurve(i),"null native polycurve segment"); segments.push_back(curve_inventory(*poly->SegmentCurve(i),depth+1)); } return J{{"Polycurve",{{"segments",segments},{"reversed",false}}}}; }
  throw std::runtime_error("unsupported native curve type");
}
std::string kind(const ON_Geometry& g) {
  if(ON_Point::Cast(&g))return "ON_Point";
  if(ON_LineCurve::Cast(&g))return "ON_LineCurve";
  if(ON_ArcCurve::Cast(&g))return "ON_ArcCurve";
  if(ON_NurbsCurve::Cast(&g))return "ON_NurbsCurve";
  if(ON_PolylineCurve::Cast(&g))return "ON_PolyCurve";
  if(ON_PolyCurve::Cast(&g))return "ON_PolyCurve";
  if(ON_NurbsSurface::Cast(&g))return "ON_NurbsSurface";
  if(ON_Mesh::Cast(&g))return "ON_Mesh";
  if(ON_PointCloud::Cast(&g))return "ON_PointCloud";
  if(ON_InstanceRef::Cast(&g))return "ON_InstanceRef";
  const auto* info=g.ClassId(); return info?std::string(info->ClassName()):"UnsupportedNativeGeometry:"+std::to_string(static_cast<unsigned>(g.ObjectType()));
}
// Little-endian mesh channels in bounded hex chunks avoid millions of
// individually allocated JSON values. Do not weld, decimate or triangulate.
J packed_mesh(const ON_Mesh& mesh,double scale) {
  const int nv=mesh.VertexCount(), nf=mesh.FaceCount();
  require(nv>0 && nf>0 && size_t(nv)<=projection_mesh_limit
    && size_t(nf)<=projection_mesh_limit,"projected mesh budget");
  const bool normals=mesh.m_N.Count()!=0, colors=mesh.m_C.Count()!=0;
  require((!normals || mesh.m_N.Count()==nv) && (!colors || mesh.m_C.Count()==nv),
          "projected mesh channels");
  J chunks=J::array();
  std::array<unsigned char,8192> buf{};
  size_t used=0;
  auto flush=[&]() { chunks.push_back(hex_encode(buf.data(),used)); used=0; };
  auto word=[&](uint64_t bits,unsigned bytes) {
    for(unsigned i=0;i<bytes;++i) {
      buf[used++]=static_cast<unsigned char>(bits>>(8*i));
      if(used==buf.size())flush();
    }
  };
  for(int i=0;i<nv;++i) {
    const auto v=mesh.Vertex(i);
    require(v.IsValid(),"invalid mesh vertex");
    for(double value:{v.x,v.y,v.z}) {
      require(std::isfinite(value*scale),"mesh vertex scale");
      word(std::bit_cast<uint64_t>(value*scale),8);
    }
    if(normals) {
      const auto& n=mesh.m_N[i];
      require(n.IsValid(),"invalid mesh normal");
      for(float value:{n.x,n.y,n.z})word(std::bit_cast<uint32_t>(value),4);
    }
    if(colors) {
      const auto c=mesh.m_C[i];
      word(c.Red(),1);word(c.Green(),1);word(c.Blue(),1);word(255-c.Alpha(),1);
    }
  }
  for(int i=0;i<nf;++i) {
    const auto& face=mesh.m_F[i];
    require(face.IsValid(nv),"invalid mesh face");
    for(int index:face.vi)word(static_cast<uint32_t>(index),4);
  }
  if(used)flush();
  J data{{"vertices",nv},{"faces",nf},{"normals",normals},{"colors",colors}};
  data["hex"]=std::move(chunks);
  return data;
}
J mesh_json(const ON_Mesh& m) {
  require(m.VertexCount()>0&&static_cast<size_t>(m.VertexCount())<=max_array&&static_cast<size_t>(m.FaceCount())<=max_array,"native mesh budget");
  J v=J::array(),f=J::array(),n=J::array(),c=J::array();
  for(int i=0;i<m.VertexCount();++i)v.push_back(point_json(m.Vertex(i)));
  for(int i=0;i<m.m_F.Count();++i) { const auto& face=m.m_F[i]; J a=J::array({face.vi[0],face.vi[1],face.vi[2]}); if(face.IsQuad())a.push_back(face.vi[3]); f.push_back(a); }
  require(m.m_N.Count()==0||m.m_N.Count()==m.VertexCount(),"native mesh normal count"); require(m.m_C.Count()==0||m.m_C.Count()==m.VertexCount(),"native mesh color count");
  for(int i=0;i<m.m_N.Count();++i)n.push_back(vector_json(ON_3dVector(m.m_N[i]))); for(int i=0;i<m.m_C.Count();++i)c.push_back(color_json(m.m_C[i]));
  return J{{"vertices",v},{"faces",f},{"normals",n},{"colors",c}};
}
// Some archives weld the ends of a short, open boundary curve to one
// vertex. Split only the joint between two naked edges on a copy. The
// curve domains, trims, surfaces, faces and original archive stay intact.
std::unique_ptr<ON_Brep> split_welded_boundary(const ON_Brep& source,double tolerance) {
  if(!ON_IsValid(tolerance) || tolerance<=0 || !source.IsValidTopology())return {};
  auto copy=std::make_unique<ON_Brep>(source);
  auto& b=*copy;
  bool changed=false;
  for(int i=0;i<b.m_E.Count();++i) {
    auto& edge=b.m_E[i];
    const int vi=edge.m_vi[0];
    if(vi!=edge.m_vi[1])continue;
    if(!edge.EdgeCurveOf() || !edge.EdgeCurveOf()->IsValid())return {};
    if(edge.IsClosed())continue;
    if(edge.m_ti.Count()!=1)return {};
    const auto box=edge.BoundingBox();
    const auto& vertex=b.m_V[vi];
    if(!box.IsValid() || !(box.Diagonal().Length()<=tolerance) ||
       !(vertex.m_tolerance>0 && vertex.m_tolerance<=tolerance))return {};
    auto& trim=b.m_T[edge.m_ti[0]];
    const int ti=b.NextTrim(trim.m_trim_index);
    if(ti<0 || ti>=b.m_T.Count())return {};
    auto& next=b.m_T[ti];
    if(trim.m_type!=ON_BrepTrim::boundary || next.m_type!=ON_BrepTrim::boundary ||
       next.m_ei<0 || next.m_ei==i || next.m_vi[0]!=vi)return {};
    auto& adjacent=b.m_E[next.m_ei];
    if(adjacent.m_ti.Count()!=1 || adjacent.m_vi[0]==adjacent.m_vi[1] ||
       !adjacent.EdgeCurveOf() || !adjacent.EdgeCurveOf()->IsValid())return {};
    const int end=trim.m_bRev3d?0:1, start=next.m_bRev3d?1:0;
    const auto p=edge.PointAtEnd(), q=edge.PointAtStart();
    const auto joint=end?p:q;
    const double gap=joint.DistanceTo(start?adjacent.PointAtEnd():adjacent.PointAtStart());
    if(!p.IsValid() || !q.IsValid() || !(p.DistanceTo(q)>0) ||
       !(p.DistanceTo(vertex.point)<=vertex.m_tolerance && q.DistanceTo(vertex.point)<=vertex.m_tolerance) ||
       !(gap<=vertex.m_tolerance))return {};
    // NewVertex may relocate m_V. Resolve both incident lists afterwards.
    const int nv=b.NewVertex(joint,gap).m_vertex_index;
    auto& old=b.m_V[vi].m_ei;
    for(int ei:{i,next.m_ei}) {
      const int index=old.Search(ei);
      if(index<0)return {};
      old.Remove(index);
      b.m_V[nv].m_ei.Append(ei);
    }
    edge.m_vi[end]=trim.m_vi[1]=adjacent.m_vi[start]=next.m_vi[0]=nv;
    changed=true;
  }
  if(!changed || !b.IsValid() || b.IsSolid())return {};
  return copy;
}

J brep_display_json(const ON_Brep& brep,bool compact=false) {
  std::vector<const ON_Mesh*> meshes;
  bool cached=true;
  for(int i=0;i<brep.m_F.Count();++i) {
    const ON_Mesh* mesh=brep.m_F[i].Mesh(ON::any_mesh);
    if(!mesh)mesh=brep.m_F[i].Mesh(ON::render_mesh);
    if(!mesh)mesh=brep.m_F[i].Mesh(ON::analysis_mesh);
    if(!mesh||mesh->VertexCount()<=0||mesh->FaceCount()<=0) { cached=false; break; }
    meshes.push_back(mesh);
  }
  // Rhino 5 files often omit cached render meshes. Public openNURBS exposes no
  // ON_Brep::CreateMesh implementation, so display generation for such BReps is
  // supplied by the OCCT kernel bridge (R5-B); here we can only merge cached faces.
  if(!cached) meshes.clear();
  ON_Mesh merged;
  if(meshes.empty()) {
    // R5-A fallback: files written without cached render meshes have no
    // ON_Brep::CreateMesh implementation in public openNURBS. Build a coarse,
    // explicitly untrimmed surface proxy so the retained BRep is still visible
    // in a build without OCCT. OCCT remains the exact/trimmed display path.
    constexpr int proxy_samples = 8;
    for(int fi=0; fi<brep.m_F.Count(); ++fi) {
      const ON_BrepFace& face = brep.m_F[fi];
      const ON_Surface* surface = face.SurfaceOf();
      if(!surface) continue;
      const ON_Interval u = surface->Domain(0);
      const ON_Interval v = surface->Domain(1);
      const int base = merged.m_V.Count();
      for(int i=0; i<=proxy_samples; ++i) {
        for(int j=0; j<=proxy_samples; ++j) {
          const ON_3dPoint point = surface->PointAt(
              u.ParameterAt(static_cast<double>(i)/proxy_samples),
              v.ParameterAt(static_cast<double>(j)/proxy_samples));
          if(static_cast<size_t>(merged.m_V.Count()) >= max_array)
            throw std::runtime_error("native BRep proxy vertex budget");
          merged.m_V.Append(ON_3fPoint(point));
        }
      }
      for(int i=0; i<proxy_samples; ++i) {
        for(int j=0; j<proxy_samples; ++j) {
          if(static_cast<size_t>(merged.m_F.Count()) >= max_array)
            throw std::runtime_error("native BRep proxy face budget");
          ON_MeshFace quad;
          const int at = base + i*(proxy_samples+1) + j;
          quad.vi[0] = at;
          quad.vi[1] = at + 1;
          quad.vi[2] = at + proxy_samples + 2;
          quad.vi[3] = at + proxy_samples + 1;
          merged.m_F.Append(quad);
        }
      }
    }
  }
  for(const auto* mesh:meshes) {
    if(!mesh||mesh->VertexCount()<=0||mesh->FaceCount()<=0)continue;
    if(static_cast<size_t>(merged.VertexCount())+static_cast<size_t>(mesh->VertexCount())>max_array
      ||static_cast<size_t>(merged.FaceCount())+static_cast<size_t>(mesh->FaceCount())>max_array)
      throw std::runtime_error("native BRep display budget");
    merged.Append(*mesh);
  }
  if(compact && (merged.VertexCount()==0 || merged.FaceCount()==0))
    return J{{"vertices",0},{"faces",0},{"normals",false},{"colors",false},{"hex",J::array()}};
  if(merged.VertexCount()==0||merged.FaceCount()==0)
    return J{{"vertices",J::array()},{"faces",J::array()},{"normals",J::array()},{"colors",J::array()}};
  if(merged.m_N.Count()!=merged.VertexCount())merged.m_N.Empty();
  if(merged.m_C.Count()!=merged.VertexCount())merged.m_C.Empty();
  return compact ? packed_mesh(merged,1.0) : mesh_json(merged);
}
J native_brep_json(const ON_Brep& brep,bool packed=false,bool compact=false) {
  require(brep.IsValid(),"native BRep validity");
  ON_Write3dmBufferArchive archive(0,max_archive_bytes,50,ON::Version());
  require(archive.WriteObject(&brep),"native BRep payload serialization");
  const size_t size=archive.SizeOfArchive();
  require(size>0 && size<=max_archive_bytes,"native BRep payload budget");
  J display = brep_display_json(brep,compact);
  // Large binary records should not cost one JSON node per byte. The
  // projection-only encoding still passes the same stream and string limits.
  if(compact || (packed && size>=65536 && size<=max_packet_bytes/2)) {
    J chunks=J::array();
    const auto* data=static_cast<const unsigned char*>(archive.Buffer());
    for(size_t offset=0;offset<size;offset+=8192)
      chunks.push_back(hex_encode(data+offset,std::min<size_t>(8192,size-offset)));
    J result=J::object();
    auto& record=result[compact?"CompactBrep":"PackedBrep"];
    record["display"]=std::move(display);
    record["hex"]=std::move(chunks);
    record["crc"]=brep.DataCRC(0);
    return result;
  }
  J payload=J::array(); const auto* payload_bytes=static_cast<const unsigned char*>(archive.Buffer());
  constexpr size_t chunk_size=32768;
  for(size_t offset=0;offset<size;offset+=chunk_size) {
    J chunk=J::array(); const size_t end=std::min(size,offset+chunk_size);
    for(size_t i=offset;i<end;++i) chunk.push_back(static_cast<unsigned>(payload_bytes[i]));
    payload.push_back(std::move(chunk));
  }
  return J{{"NativeBrep",{{"display",std::move(display)},{"payload",std::move(payload)},{"crc",brep.DataCRC(0)}}}};
}

// Compute the expected transformed BRep fingerprints from the held export packet.
// Rust checks the packet identity, object IDs and response budgets before using these.
J expected_brep_fingerprints(const J& p) {
  fields(p,{"schema_version","mode","document"});
  require(count(p["schema_version"],1)==1 && text(p["mode"])=="geometry_only_current","unsupported export packet");
  const auto& d=p["document"]; const auto& entities=d["entities"]; const auto& definitions=d["definitions"];
  require(entities.is_object() && entities.size()<=max_records && definitions.is_object() && definitions.size()<=max_records,"expected BRep table budget");
  J values=J::array();std::set<std::string> ids;
  auto add=[&](const J& e) {
    require(e.is_object() && e.contains("id") && e.contains("geometry") && e.contains("placement"),"expected BRep entity");
    const auto& g=e["geometry"];if(!g.is_object() || !g.contains("NativeBrep"))return;
    const auto key=id_string(uuid(e["id"]));require(ids.insert(key).second,"expected BRep duplicate id");
    const auto& input=g["NativeBrep"];fields(input,{"payload","crc"});
    const auto& chunks=input["payload"];require(chunks.is_array()&&!chunks.empty(),"expected BRep chunks");
    std::vector<unsigned char> bytes;
    for(const auto& chunk:chunks) {
      require(chunk.is_array()&&chunk.size()<=max_array,"expected BRep chunk budget");
      require(bytes.size()+chunk.size()<=max_archive_bytes,"expected BRep bytes");
      for(const auto& byte:chunk)bytes.push_back(static_cast<unsigned char>(count(byte,255)));
    }
    ON_Read3dmBufferArchive reader(bytes.size(),bytes.data(),true,50,ON::Version());ON_Object* raw=nullptr;
    require(reader.ReadObject(&raw)==1 && raw,"expected BRep payload read");std::unique_ptr<ON_Object> owner(raw);
    auto* brep=ON_Brep::Cast(raw);require(brep && brep->IsValid(),"expected source BRep");
    const unsigned source_crc=brep->DataCRC(0);
    require(brep->Transform(matrix(e["placement"])) && brep->IsValid(),"expected transformed BRep");
    ON_Write3dmBufferArchive archive(0,max_archive_bytes,50,ON::Version());
    require(archive.WriteObject(brep),"expected BRep serialization");
    values.push_back(J{{"id",key},{"source_crc",source_crc},{"crc",brep->DataCRC(0)},{"payload_bytes",archive.SizeOfArchive()}});
    require(values.size()<=max_records,"expected BRep count");
  };
  for(auto i=entities.begin();i!=entities.end();++i)add(i.value());
  for(auto i=definitions.begin();i!=definitions.end();++i) {
    const auto& members=i.value()["members"];require(members.is_array()&&members.size()<=max_records,"expected BRep members");
    for(const auto& member:members)add(member);
  }
  return J{{"schema_version",1},{"status","expected_brep_fingerprints"},{"objects",values}};
}
bool exact_curve_parameters(const ON_Curve& curve,size_t depth);
J geometry_inventory(const ON_Geometry& g, double source_scale=1.0, bool* reparameterized=nullptr,bool packed=false,bool compact=false) {
  require(g.IsValid(),"invalid native geometry");
  // A BRep payload is binary and cannot be scaled by geometry_to_mm().
  // Transform an owned copy before extracting both the payload and display.
  if(source_scale!=1.0 && (ON_Brep::Cast(&g) || (ON_Surface::Cast(&g) && !ON_NurbsSurface::Cast(&g)))) {
    std::unique_ptr<ON_Geometry> copy(ON_Geometry::Cast(g.Duplicate()));
    require(copy && copy->Transform(ON_Xform::ScaleTransformation(ON_3dPoint::Origin,source_scale)),
            "surface unit conversion");
    if(packed && ON_Brep::Cast(copy.get()) && !copy->IsValid()) {
      // The original was checked above. A scaled copy can fail SDK validity
      // on old trims. Keep only a complete cached tessellation as fallback.
      const auto& original=*ON_Brep::Cast(&g);
      for(int i=0;i<original.m_F.Count();++i) {
        const auto* mesh=original.m_F[i].Mesh(ON::any_mesh);
        require(mesh && mesh->VertexCount()>0 && mesh->FaceCount()>0 && mesh->IsValid(),
                "scaled BRep invalid and no complete cached display");
      }
      return J{{"Mesh",brep_display_json(original)}};
    }
    return geometry_inventory(*copy,1.0,nullptr,packed,compact);
  }
  if(const auto* p=ON_Point::Cast(&g))return J{{"Point",point_json(p->point)}};
  if(const auto* c=ON_Curve::Cast(&g)) {
    if(!exact_curve_parameters(*c,0)) {
      // Unequal spans cannot use Lamynus's equal-span polycurve. Keep the
      // original parameters only when the SDK certifies the NURBS map.
      ON_NurbsCurve exact;
      const int form=c->GetNurbForm(exact);
      require((form==1 || (form==2 && reparameterized)) && exact.IsValid() && exact.Domain()==c->Domain(),
              "polycurve has no parameter-preserving NURBS form");
      if(form==2)*reparameterized=true;
      return J{{"Curve",curve_inventory(exact)}};
    }
    return J{{"Curve",curve_inventory(*c)}};
  }
  if(const auto* s=ON_NurbsSurface::Cast(&g)) {
    const int nu=s->CVCount(0),nv=s->CVCount(1); require(nu>0&&nv>0&&static_cast<size_t>(nu)<=max_array/static_cast<size_t>(nv)&&s->Dimension()==3,"native surface grid/dimension budget"); J p=J::array(),w=J::array(),knots=J::array();
    for(int u=0;u<nu;++u)for(int v=0;v<nv;++v) { ON_3dPoint pt; require(s->GetCV(u,v,pt),"native surface Euclidean pole"); p.push_back(point_json(pt)); w.push_back(s->Weight(u,v)); }
    for(int dir=0;dir<2;++dir) { require(s->KnotCount(dir)>0&&static_cast<size_t>(s->KnotCount(dir))<=max_array,"native surface knot budget"); J k=J::array(); k.push_back(s->Knot(dir,0)); for(int i=0;i<s->KnotCount(dir);++i)k.push_back(s->Knot(dir,i)); k.push_back(s->Knot(dir,s->KnotCount(dir)-1)); knots.push_back(k); }
    return J{{"Surface",{{"degree",J::array({s->Degree(0),s->Degree(1)})},{"size",J::array({nu,nv})},{"poles",p},{"weights",w},{"knots",knots},{"domain",J::array({interval_json(s->Domain(0)),interval_json(s->Domain(1))})},{"periodic",J::array({s->IsPeriodic(0),s->IsPeriodic(1)})},{"reversed",false}}}};
  }
  if(const auto* hatch=ON_Hatch::Cast(&g)) {
    J vertices=J::array(), faces=J::array(), loops=J::array(); size_t total=0;
    for(int loop_index=0;loop_index<hatch->LoopCount();++loop_index) {
      const auto* loop=hatch->Loop(loop_index); require(loop&&loop->Curve(),"native hatch loop/curve");
      const auto* curve=loop->Curve(); const auto domain=curve->Domain(); require(domain.IsIncreasing(),"native hatch loop domain");
      const int samples=64; const uint32_t base=static_cast<uint32_t>(total); J loop_points=J::array();
      for(int s=0;s<samples;++s) { const double t=domain.ParameterAt(static_cast<double>(s)/samples); const auto p=curve->PointAt(t); const auto world=hatch->Plane().PointAt(p.x,p.y); vertices.push_back(point_json(world)); loop_points.push_back(point_json(world)); ++total; require(total<=max_array,"native hatch display budget"); }
      loops.push_back(loop_points);
      if(loop_index==0) for(int s=1;s+1<samples;++s) faces.push_back(J::array({base,base+static_cast<uint32_t>(s),base+static_cast<uint32_t>(s+1)}));
    }
    J display{{"vertices",vertices},{"faces",faces},{"normals",J::array()},{"colors",J::array()}};
    return J{{"Hatch",{{"display",display},{"loops",loops},{"pattern","#"+std::to_string(hatch->PatternIndex())},{"color",J::array({255,255,255,255})}}}};
  }
  if(const auto* light=ON_Light::Cast(&g)) { const auto location=light->Location(); const auto direction=light->Direction(); return J{{"Light",{{"display",point_json(location)},{"location",point_json(location)},{"direction",point_json(direction)},{"diffuse",color_json(light->Diffuse())},{"intensity",light->Intensity()},{"style",static_cast<unsigned>(light->Style())}}}}; }
  if(const auto* m=ON_Mesh::Cast(&g)) return J{{"Mesh",mesh_json(*m)}};
  if(const auto* brep=ON_Brep::Cast(&g)) return native_brep_json(*brep,packed,compact);
  if(const auto* extrusion=ON_Extrusion::Cast(&g)) {
    std::unique_ptr<ON_Brep> brep(extrusion->BrepForm(nullptr));
    require(brep!=nullptr,"extrusion cannot be converted to BRep");
    return native_brep_json(*brep,packed,compact);
  }
  if(const auto* surface=ON_Surface::Cast(&g); surface && !ON_ClippingPlaneSurface::Cast(&g)) {
    ON_NurbsSurface nurbs;
    if(surface->GetNurbForm(nurbs)==1 && nurbs.IsValid())return geometry_inventory(nurbs);
    std::unique_ptr<ON_Brep> brep(surface->BrepForm(nullptr));
    require(brep!=nullptr,"surface has no BRep form");
    return native_brep_json(*brep,packed,compact);
  }
  if(const auto* subd=ON_SubD::Cast(&g)) {
    // Public openNURBS has no exact SubD BrepForm. Bound the refinement
    // before allocating and explicitly classify the result as a display mesh.
    require(subd->FaceCount()<=max_array,"SubD face budget");
    ON_SubD refined(*subd);
    for(unsigned level=0;level<2;++level) {
      if(refined.GlobalSubdivideQuadCount()>max_array/4)break;
      require(refined.GlobalSubdivide(),"SubD refinement failed");
    }
    ON_Mesh mesh;
    require(refined.GetControlNetMesh(&mesh,ON_SubDGetControlNetMeshPriority::Geometry)==&mesh,"SubD mesh unavailable");
    return J{{"Mesh",mesh_json(mesh)}};
  }
  if(const auto* cloud=ON_PointCloud::Cast(&g)) {
    require(cloud->m_P.Count()>0&&static_cast<size_t>(cloud->m_P.Count())<=max_array,"native cloud budget"); require(cloud->m_N.Count()==0||cloud->m_N.Count()==cloud->m_P.Count(),"native cloud normal count"); require(cloud->m_C.Count()==0||cloud->m_C.Count()==cloud->m_P.Count(),"native cloud color count");
    J p=J::array(),n=J::array(),c=J::array(); for(int i=0;i<cloud->m_P.Count();++i)p.push_back(point_json(cloud->m_P[i])); for(int i=0;i<cloud->m_N.Count();++i)n.push_back(vector_json(cloud->m_N[i])); for(int i=0;i<cloud->m_C.Count();++i)c.push_back(color_json(cloud->m_C[i]));
    return J{{"Cloud",{{"points",p},{"normals",n},{"colors",c},{"hidden",J::array()}}}};
  }
  if(const auto* i=ON_InstanceRef::Cast(&g))return J{{"Instance",id_string(i->m_instance_definition_uuid)}};
  throw std::runtime_error("native family not represented by owned geometry schema");
}
J inspect(const std::filesystem::path& path) {
  require(std::filesystem::file_size(path)<=max_archive_bytes,"archive file-byte budget"); ONX_Model model; ON_wString log_text; ON_TextLog log(log_text);
  { File file(path); ON_BinaryFile archive(ON::archive_mode::read3dm,file.value); require(model.Read(archive,&log),"native archive read"); require(archive.BadCRCCount()==0 && archive.CriticalErrorCount()==0,"native archive CRC/critical errors"); }
  const auto& tolerances=model.m_settings.m_ModelUnitsAndTolerances;
  J result{{"schema_version",1},{"status","inspected"},{"archive_version",model.m_3dm_file_version},{"model_unit",unit_string(tolerances.m_unit_system.UnitSystem())},{"model_tolerance",{{"absolute_mm",tolerances.m_absolute_tolerance},{"relative",tolerances.m_relative_tolerance},{"angular_rad",tolerances.m_angle_tolerance}}},{"page_unit",unit_string(model.m_settings.m_PageUnitsAndTolerances.m_unit_system.UnitSystem())},{"objects",J::array()},{"layers",J::array()},{"definitions",J::array()},{"diagnostics",J::array()}};
  std::map<int,std::string> layers; std::map<std::string,std::string> layer_parents; size_t count_records=0;
  ONX_ModelComponentIterator layer_it(model,ON_ModelComponent::Type::Layer);
  for(const auto* c=layer_it.FirstComponent();c;c=layer_it.NextComponent()) {
    require(++count_records<=max_records,"native layer budget"); const auto* l=ON_Layer::Cast(c); require(l&&l->IsValid()&&!ON_UuidIsNil(l->Id()),"native layer validity/identity"); operation_record="inspect layer "+id_string(l->Id()); require(layers.emplace(l->Index(),id_string(l->Id())).second,"native duplicate layer index"); require(layer_parents.emplace(id_string(l->Id()),ON_UuidIsNil(l->ParentLayerId())?"":id_string(l->ParentLayerId())).second,"native duplicate layer UUID");
    result["layers"].push_back(J{{"id",id_string(l->Id())},{"name",native_text(l->Name())},{"parent",nullable_id(l->ParentLayerId())},{"visible",l->IsVisible()},{"locked",l->IsLocked()},{"color",color_json(l->Color())},{"native_index",l->Index()}});
  }
  for(const auto& [id,parent]:layer_parents) { (void)parent; std::string cursor=id; std::set<std::string> visited; while(!cursor.empty()) { require(layer_parents.contains(cursor)&&visited.insert(cursor).second&&visited.size()<=max_depth,"native layer missing parent/cycle/depth"); cursor=layer_parents.at(cursor); } }
  const auto current=model.m_settings.CurrentLayerId(); const auto current_index=model.m_settings.CurrentLayerIndex(); result["current_layer"]=ON_UuidIsNil(current)?(layers.contains(current_index)?J(layers.at(current_index)):J(nullptr)):J(id_string(current));
  ONX_ModelComponentIterator defs(model,ON_ModelComponent::Type::InstanceDefinition); count_records=0;
  std::set<std::string> definition_members,definition_ids,observed_members;
  std::map<std::string,std::vector<std::string>> definition_children;
  std::map<std::string,std::string> member_definitions;
  for(const auto* c=defs.FirstComponent();c;c=defs.NextComponent()) {
    require(++count_records<=max_records,"native definition budget"); const auto* d=ON_InstanceDefinition::Cast(c); require(d&&d->IsValid()&&!ON_UuidIsNil(d->Id()),"native definition validity/identity"); operation_record="inspect definition "+id_string(d->Id()); require(definition_ids.insert(id_string(d->Id())).second,"native duplicate definition UUID"); definition_children.emplace(id_string(d->Id()),std::vector<std::string>{}); const auto& ids=d->InstanceGeometryIdList(); require(static_cast<size_t>(ids.Count())<=max_records,"native definition member budget"); J members=J::array();
    for(int i=0;i<ids.Count();++i) { require(!ON_UuidIsNil(ids[i]),"native nil member UUID"); const auto id=id_string(ids[i]); require(definition_members.insert(id).second,"native member shared by definitions"); member_definitions.emplace(id,id_string(d->Id())); members.push_back(id); }
    result["definitions"].push_back(J{{"id",id_string(d->Id())},{"label",native_text(d->Name())},{"members",members},{"model_unit",unit_string(d->UnitSystem().UnitSystem())},{"linked",d->IsLinkedType()}});
    if(d->IsLinkedType())result["diagnostics"].push_back("linked definition retained as inventory only; external file not loaded");
  }
  ONX_ModelComponentIterator objects(model,ON_ModelComponent::Type::ModelGeometry); count_records=0;
  for(const auto* c=objects.FirstComponent();c;c=objects.NextComponent()) {
    require(++count_records<=max_records,"native object budget"); const auto* item=ON_ModelGeometryComponent::Cast(c); require(item,"native geometry component type"); const auto* g=item->Geometry(nullptr); const auto* a=item->Attributes(nullptr); require(g&&a,"native geometry/attributes missing"); operation_record="inspect entity "+id_string(a->m_uuid);
    require(g->IsValid() && a->IsValid() && !ON_UuidIsNil(a->m_uuid),"native geometry/attributes/identity invalid");
    require(layers.contains(a->m_layer_index),"native object missing layer"); const bool member=a->IsInstanceDefinitionObject(); require(member==definition_members.contains(id_string(a->m_uuid)),"native definition-member mode/reference mismatch"); if(member)require(observed_members.insert(id_string(a->m_uuid)).second,"native duplicate member UUID");
    J object{{"id",id_string(a->m_uuid)},{"label",native_text(a->m_name)},{"is_definition_member",member},{"native_kind",kind(*g)},{"placement",matrix_json(ON_Xform::IdentityTransformation)},{"attributes",{{"layer",layers.at(a->m_layer_index)},{"visible",a->IsVisible()},{"locked",a->Mode()==ON::locked_object},{"color",a->ColorSource()==ON::color_from_object?color_json(a->m_color):J(nullptr)},{"color_source",a->ColorSource()==ON::color_from_layer?"layer":a->ColorSource()==ON::color_from_object?"object":"unsupported_native_source"}}},{"diagnostics",J::array()}};
    if(const auto* instance=ON_InstanceRef::Cast(g)) { require(definition_ids.contains(id_string(instance->m_instance_definition_uuid)),"native instance missing definition"); object["placement"]=matrix_json(instance->m_xform); if(member)definition_children.at(member_definitions.at(id_string(a->m_uuid))).push_back(id_string(instance->m_instance_definition_uuid)); }
    try { object["geometry"]=geometry_inventory(*g); }
    catch(const std::runtime_error& error) { object["geometry"]=nullptr; object["diagnostics"].push_back(error.what()); }
    if(ON_PointCloud::Cast(g))object["diagnostics"].push_back("cloud hidden flags are runtime-only and absent from native 3DM");
    if(const auto* c=ON_Curve::Cast(g); c && contains_periodic_outer_metadata(*c)) object["diagnostics"].push_back("expanded periodic outer knots use Lamynus user data; external edits may remove or invalidate it");
    if(const auto* c=ON_Curve::Cast(g); c && contains_short_line_metadata(*c)) object["diagnostics"].push_back("short line uses degree-one NURBS and Lamynus user data; external edits may remove or invalidate the metadata");
    if(a->ColorSource()!=ON::color_from_layer&&a->ColorSource()!=ON::color_from_object)object["diagnostics"].push_back("native color source is not represented by owned attributes");
    result["objects"].push_back(std::move(object));
  }
  require(definition_members==observed_members,"native missing definition members");
  std::map<std::string,size_t> heights; std::set<std::string> active;
  std::function<size_t(const std::string&,size_t)> visit=[&](const std::string& id,size_t depth)->size_t {
    require(depth<=max_depth,"native definition depth budget");
    if(heights.contains(id)) { require(heights.at(id)<=max_depth-depth,"native cached definition depth budget"); return heights.at(id); }
    require(active.insert(id).second,"native definition cycle"); size_t height=0;
    for(const auto& child:definition_children.at(id))height=std::max(height,visit(child,depth+1)+1);
    require(height<=max_depth-depth,"native longest definition depth budget"); heights.emplace(id,height); active.erase(id); return height;
  };
  for(const auto& id:definition_ids)(void)visit(id,0);
  return result;
}

// Source inventory is deliberately separate from schema-1 current-state
// conversion. It describes decoded native records and the original archive;
// it does not create a merged archive or grant an application capability.
using Type = ON_ModelComponent::Type;
using Table = ON_3dmArchiveTableType;
size_t source_record_count=0;
// Explicit opt-in diagnostic: expose the opaque RhinoScript payload only for
// the matching class, attached to the owning object in the source inventory.
bool matrix_gem_payloads=false;
struct SourceHash {
#ifdef _WIN32
  BCRYPT_ALG_HANDLE algorithm=nullptr; BCRYPT_HASH_HANDLE hash=nullptr;
  SourceHash() {
    require(BCryptOpenAlgorithmProvider(&algorithm,BCRYPT_SHA256_ALGORITHM,nullptr,0)>=0,"source SHA256 provider");
    if(BCryptCreateHash(algorithm,&hash,nullptr,0,nullptr,0,0)<0) { BCryptCloseAlgorithmProvider(algorithm,0); algorithm=nullptr; throw std::runtime_error("source SHA256 hash"); }
  }
  ~SourceHash() { if(hash)BCryptDestroyHash(hash); if(algorithm)BCryptCloseAlgorithmProvider(algorithm,0); }
  void update(unsigned char* data, size_t size) {
    require(BCryptHashData(hash, data, static_cast<ULONG>(size), 0) >= 0, "source SHA256 update");
  }
  void finish(unsigned char* digest) {
    require(BCryptFinishHash(hash, digest, 32, 0) >= 0, "source SHA256 finish");
  }
#elif defined(__APPLE__)
  CC_SHA256_CTX state{};
  SourceHash() { require(CC_SHA256_Init(&state) == 1, "source SHA256 provider"); }
  void update(unsigned char* data, size_t size) {
    require(CC_SHA256_Update(&state, data, static_cast<CC_LONG>(size)) == 1, "source SHA256 update");
  }
  void finish(unsigned char* digest) {
    require(CC_SHA256_Final(digest, &state) == 1, "source SHA256 finish");
  }
#elif defined(__linux__)
  std::unique_ptr<EVP_MD_CTX, decltype(&EVP_MD_CTX_free)> state{EVP_MD_CTX_new(), EVP_MD_CTX_free};
  SourceHash() {
    require(state && EVP_DigestInit_ex(state.get(), EVP_sha256(), nullptr) == 1, "source SHA256 provider");
  }
  void update(unsigned char* data, size_t size) {
    require(EVP_DigestUpdate(state.get(), data, size) == 1, "source SHA256 update");
  }
  void finish(unsigned char* digest) {
    require(EVP_DigestFinal_ex(state.get(), digest, nullptr) == 1, "source SHA256 finish");
  }
#endif
  SourceHash(const SourceHash&)=delete; SourceHash& operator=(const SourceHash&)=delete;
};
std::string source_sha256(FILE* file,uintmax_t expected_bytes,unsigned char* snapshot=nullptr) {
  require(held_file_size(file)>=0&&static_cast<uintmax_t>(held_file_size(file))==expected_bytes,"source held-byte size changed");
  require(std::fseek(file,0,SEEK_SET)==0,"rewind held source for SHA256"); SourceHash hash; unsigned char buffer[8192]{}; uintmax_t bytes=0;
  for(;;) { const auto n=std::fread(buffer,1,sizeof(buffer),file); require(!std::ferror(file),"read held source SHA256");
    require(bytes<=expected_bytes && n<=expected_bytes-bytes,"source SHA256 byte budget"); bytes+=n;
    if(n) {
      hash.update(buffer,n);
      if(snapshot)std::memcpy(snapshot+static_cast<size_t>(bytes-n),buffer,n);
    }
    if(n<sizeof(buffer))break;
  }
  require(bytes==expected_bytes&&static_cast<uintmax_t>(held_file_size(file))==expected_bytes,"source held-byte size changed");
  unsigned char digest[32]{}; hash.finish(digest);
  std::string result; result.reserve(64); constexpr char hex[]="0123456789abcdef";
  for(const auto b:digest) { result.push_back(hex[b>>4]); result.push_back(hex[b&15]); }
  require(std::fseek(file,0,SEEK_SET)==0,"rewind held source after SHA256"); return result;
}
J source_resolution(const std::filesystem::path& path) {
  auto input=packet(path); fields(input,{"schema_version","model_mm_per_unit","page_mm_per_unit","definition_mm_per_unit"});
  require(count(input["schema_version"],1)==1,"source resolution schema version");
  for(const auto* field:{"model_mm_per_unit","page_mm_per_unit"})if(!input[field].is_null())require(real(input[field])>0,"positive source resolution factor");
  const auto& definitions=input["definition_mm_per_unit"]; require(definitions.is_object()&&definitions.size()<=max_records,"source definition resolution budget");
  for(auto entry=definitions.begin();entry!=definitions.end();++entry) {
    require(id_string(uuid(J(entry.key())))==entry.key(),"canonical definition resolution UUID"); require(real(entry.value())>0,"positive definition resolution factor");
  }
  return input;
}
J resolved_unit(const J& original,const J& explicit_factor,bool mandatory) {
  const bool unresolved=original["requires_resolution"].get<bool>();
  if(unresolved&&explicit_factor.is_null()) { require(!mandatory,"explicit model/page unit resolution required"); return nullptr; }
  const double scale=unresolved?real(explicit_factor):real(original["millimeters_per_unit"]);
  require(std::isfinite(scale)&&scale>0,"positive finite resolved unit factor");
  if(!unresolved&&!explicit_factor.is_null())require(real(explicit_factor)==scale,"conflicting declared unit override");
  return J{{"millimeters_per_unit",scale},{"resolved_by",unresolved?"explicit":"declared"},{"original_native_enum",original["native_enum"]}};
}
std::string component_type(Type t) {
  switch(t) {
    case Type::Image:return "Image"; case Type::TextureMapping:return "TextureMapping";
    case Type::RenderMaterial:return "RenderMaterial"; case Type::LinePattern:return "LinePattern";
    case Type::Layer:return "Layer"; case Type::Group:return "Group"; case Type::TextStyle:return "TextStyle";
    case Type::DimStyle:return "DimStyle"; case Type::RenderLight:return "RenderLight";
    case Type::HatchPattern:return "HatchPattern"; case Type::InstanceDefinition:return "InstanceDefinition";
    case Type::ModelGeometry:return "ModelGeometry"; case Type::HistoryRecord:return "HistoryRecord";
    case Type::SectionStyle:return "SectionStyle"; case Type::Markup:return "Markup";
    case Type::PageViewGroup:return "PageViewGroup";
    default:throw std::runtime_error("unsupported native component type");
  }
}
std::string bounded_native_text(const ON_wString& value) {
  require(value.Length()<=4096,"native string budget"); const ON_String encoded(value);
  require(encoded.Length()>=0&&encoded.Length()<=4096,"native UTF-8 string budget");
  const std::string s(encoded.Array()?encoded.Array():"",static_cast<size_t>(encoded.Length()));
  require(s.size()<=4096 && s.find('\0')==std::string::npos,"native UTF-8 string budget/NUL"); return s;
}
std::string native_kind(const ON_Object& value) {
  const auto* c=value.ClassId(); require(c,"native class identity"); return c->ClassName();
}
J native_class(const ON_Object& value) {
  const auto* c=value.ClassId(); require(c,"native class identity"); return id_string(c->Uuid());
}
std::string hash_bytes(const void* data,size_t bytes) {
  require(bytes<=max_archive_bytes && (bytes==0 || data),"native payload size/pointer budget");
  return native_text(ON_SHA1_Hash::BufferContentHash(data,bytes).ToString(false));
}
J native_userdata(const ON_Object& value) {
  J result=J::array(); size_t count_=0;
  for(const auto* data=value.FirstUserData();data;data=data->Next()) {
    require(++count_<=max_records&&++source_record_count<=max_records,"native userdata aggregate record budget");
    J record{{"class_id",id_string(data->UserDataClassUuid())},{"application_id",nullable_id(data->m_application_uuid)},
      {"item_id",nullable_id(data->m_userdata_uuid)},{"unknown",data->IsUnknownUserData()},
      {"copy_count",data->m_userdata_copycount},{"native_sizeof_bytes",data->SizeOf()},{"opaque_references",true}};
    if(const auto* unknown=ON_UnknownUserData::Cast(data)) {
      require(unknown->m_sizeof_buffer>=0,"negative native userdata buffer");
      const auto n=static_cast<size_t>(unknown->m_sizeof_buffer);
      record["byte_length"]=n; record["payload_sha1"]=hash_bytes(unknown->m_buffer,n);
      record["archive_version"]=unknown->m_3dm_version;
      record["opennurbs_version"]=unknown->m_3dm_opennurbs_version_number;
      if(matrix_gem_payloads && data->UserDataClassUuid()==ON_UuidFromString("6a71178f-78ee-44ca-b329-6a45abc7fe76")
          && data->m_application_uuid==ON_UuidFromString("1c7a3523-9a8f-4cec-a8e0-310f580536a7")) {
        require(n<=1024*1024,"Matrix gem user-data payload budget");
        record["payload_hex"]=hex_encode(unknown->m_buffer,n);
      }
    }
    result.push_back(std::move(record));
  }
  return result;
}
J native_units(const ON_3dmUnitsAndTolerances& value) {
  const auto& u=value.m_unit_system; const auto tag=u.UnitSystem();
  const double meters=u.MetersPerUnit(ON_DBL_QNAN),millimeters=u.MillimetersPerUnit(ON_DBL_QNAN);
  const bool unresolved=tag==ON::LengthUnitSystem::None || tag==ON::LengthUnitSystem::Unset
    || !u.IsValid() || !std::isfinite(meters) || meters<=0 || !std::isfinite(millimeters) || millimeters<=0;
  require(std::isfinite(value.m_absolute_tolerance)&&value.m_absolute_tolerance>0
    &&std::isfinite(value.m_angle_tolerance)&&value.m_angle_tolerance>0&&value.m_angle_tolerance<=ON_PI
    &&std::isfinite(value.m_relative_tolerance)&&value.m_relative_tolerance>0&&value.m_relative_tolerance<1,
    "invalid native source tolerances");
  return J{{"native_enum",static_cast<unsigned>(tag)},{"name",bounded_native_text(u.UnitSystemName())},
    {"meters_per_unit",unresolved?J(nullptr):J(meters)},{"millimeters_per_unit",unresolved?J(nullptr):J(millimeters)},
    {"requires_resolution",unresolved},{"absolute_tolerance",value.m_absolute_tolerance},
    {"angle_tolerance_radians",value.m_angle_tolerance},{"relative_tolerance",value.m_relative_tolerance},
    {"distance_display_mode",static_cast<unsigned>(value.m_distance_display_mode)},
    {"distance_display_precision",value.m_distance_display_precision}};
}
J definition_units(const ON_UnitSystem& u) {
  ON_3dmUnitsAndTolerances value; value.m_unit_system=u; auto result=native_units(value);
  // An instance definition stores a unit system, not document tolerances.
  for(const auto* field:{"absolute_tolerance","angle_tolerance_radians","relative_tolerance","distance_display_mode","distance_display_precision"})result.erase(field);
  return result;
}
J reference(const char* role,Type type,ON_UUID id,int index=ON_UNSET_INT_INDEX) {
  return J{{"role",role},{"component_type",component_type(type)},{"id",nullable_id(id)},
    {"native_index",index==ON_UNSET_INT_INDEX?J(nullptr):J(index)}};
}
void material_references(J& refs,const ON_RenderingAttributes& a) {
  require(static_cast<size_t>(a.m_materials.Count())<=max_records,"native render material reference budget");
  for(int i=0;i<a.m_materials.Count();++i) {
    const auto& m=a.m_materials[i];
    for(const auto& item:std::initializer_list<std::pair<const char*,ON_UUID>>{{"render_material",m.m_material_id},{"backface_material",m.m_material_backface_id}}) {
      if(ON_UuidIsNil(item.second))continue;
      auto r=reference(item.first,Type::RenderMaterial,item.second); r["application_id"]=nullable_id(m.m_plugin_id); refs.push_back(std::move(r));
    }
  }
}
J attribute_inventory(const ON_3dmObjectAttributes& a,J& refs) {
  require(a.IsValid() && !ON_UuidIsNil(a.m_uuid),"invalid native attributes/identity");
  refs.push_back(reference("layer",Type::Layer,ON_nil_uuid,a.m_layer_index));
  refs.push_back(reference("material",Type::RenderMaterial,ON_nil_uuid,a.m_material_index));
  refs.push_back(reference("line_pattern",Type::LinePattern,ON_nil_uuid,a.m_linetype_index));
  require(a.GroupCount()>=0&&static_cast<size_t>(a.GroupCount())<=max_records,"native group reference budget");
  J groups=J::array(); for(int i=0;i<a.GroupCount();++i) { const int index=a.GroupList()[i]; groups.push_back(index); refs.push_back(reference("group",Type::Group,ON_nil_uuid,index)); }
  material_references(refs,a.m_rendering_attributes);
  require(static_cast<size_t>(a.m_rendering_attributes.m_mappings.Count())<=max_records,"native mapping reference budget");
  for(int i=0;i<a.m_rendering_attributes.m_mappings.Count();++i) {
    const auto& m=a.m_rendering_attributes.m_mappings[i]; require(static_cast<size_t>(m.m_mapping_channels.Count())<=max_records,"native mapping channel budget");
    for(int k=0;k<m.m_mapping_channels.Count();++k) {
      const auto& channel=m.m_mapping_channels[k]; if(ON_UuidIsNil(channel.m_mapping_id))continue;
      auto r=reference("texture_mapping",Type::TextureMapping,channel.m_mapping_id);
      r["application_id"]=nullable_id(m.m_plugin_id); r["channel_id"]=channel.m_mapping_channel_id; r["transform"]=matrix_json(channel.m_object_xform); refs.push_back(std::move(r));
    }
  }
  return J{{"layer",nullptr},{"visible",a.IsVisible()},{"locked",a.Mode()==ON::locked_object},
    {"color",a.ColorSource()==ON::color_from_object?color_json(a.m_color):J(nullptr)},
    {"color_source",static_cast<unsigned>(a.ColorSource())},{"material_source",static_cast<unsigned>(a.MaterialSource())},
    {"line_pattern_source",static_cast<unsigned>(a.LinetypeSource())},{"mode",static_cast<unsigned>(a.Mode())},
    {"native_layer_index",a.m_layer_index},{"native_material_index",a.m_material_index},{"native_line_pattern_index",a.m_linetype_index},
    {"groups",groups},{"viewport_id",nullable_id(a.m_viewport_id)},{"space",static_cast<unsigned>(a.m_space)},
    {"display_order",a.m_display_order},{"plot_weight_mm",a.m_plot_weight_mm},{"plot_color",a.PlotColorSource()==ON::plot_color_from_object?color_json(a.m_plot_color):J(nullptr)},{"plot_color_source",static_cast<unsigned>(a.PlotColorSource())},{"plot_weight_source",static_cast<unsigned>(a.PlotWeightSource())},{"userdata",native_userdata(a)}};
}
J record_fingerprint(const ON_Object& value,int version,unsigned ov) {
  require(value.SizeOf()<=2*1024*1024,"source classification serialization budget");
  const int errors=ON_GetErrorCount(),warnings=ON_GetWarningCount();
  ON_Write3dmBufferArchive archive(0,2*1024*1024,version,ov); require(value.Write(archive)&&archive.SizeOfArchive()<=2*1024*1024,"source classification native serialization");
  if(ON_GetErrorCount()!=errors||ON_GetWarningCount()!=warnings)throw std::runtime_error("source classification serialization diagnostics: "+native_kind(value));
  return J{{"byte_length",archive.SizeOfArchive()},{"sha1",hash_bytes(archive.Buffer(),archive.SizeOfArchive())}};
}
J preservation(const J& actual,const J& defaults) {
  J result{{"admission_required",true},{"default_fields",J::object()},{"nondefault_fields",J::object()}};
  for(auto field=actual.begin();field!=actual.end();++field)result[defaults.contains(field.key())&&defaults[field.key()]==field.value()?"default_fields":"nondefault_fields"][field.key()]=field.value();
  return result;
}
J attr_values(const ON_3dmObjectAttributes& a,const J& userdata) {
  J groups=J::array(),display=J::array(),render=J::array(),mapping=J::array();
  for(int i=0;i<a.GroupCount();++i)groups.push_back(a.GroupList()[i]);
  require(static_cast<size_t>(a.m_dmref.Count())<=max_records,"source display override budget");
  for(int i=0;i<a.m_dmref.Count();++i)display.push_back(J{{"viewport_id",nullable_id(a.m_dmref[i].m_viewport_id)},{"display_material_id",nullable_id(a.m_dmref[i].m_display_material_id)}});
  material_references(render,a.m_rendering_attributes);
  for(int i=0;i<a.m_rendering_attributes.m_mappings.Count();++i) { const auto& m=a.m_rendering_attributes.m_mappings[i];
    for(int k=0;k<m.m_mapping_channels.Count();++k) { const auto& c=m.m_mapping_channels[k]; mapping.push_back(J{{"application_id",nullable_id(m.m_plugin_id)},{"channel_id",c.m_mapping_channel_id},{"mapping_id",nullable_id(c.m_mapping_id)},{"transform",matrix_json(c.m_object_xform)}}); }
  }
  const auto frame=a.ObjectFrame(ON_COMPONENT_INDEX());
  return J{{"color_source",static_cast<unsigned>(a.ColorSource())},{"native_color",color_json(a.m_color)},{"url",bounded_native_text(a.m_url)},
    {"material_source",static_cast<unsigned>(a.MaterialSource())},{"native_material_index",a.m_material_index},
    {"line_pattern_source",static_cast<unsigned>(a.LinetypeSource())},{"native_line_pattern_index",a.m_linetype_index},
    {"groups",groups},{"viewport_id",nullable_id(a.m_viewport_id)},{"space",static_cast<unsigned>(a.m_space)},
    {"display_order",a.m_display_order},{"plot_color",color_json(a.m_plot_color)},{"plot_color_source",static_cast<unsigned>(a.PlotColorSource())},
    {"plot_weight_mm",a.m_plot_weight_mm},{"plot_weight_source",static_cast<unsigned>(a.PlotWeightSource())},
    {"wire_density",a.m_wire_density},{"object_decoration",static_cast<unsigned>(a.m_object_decoration)},
    {"display_mode_overrides",display},{"render_material_references",render},{"texture_mapping_channels",mapping},
    {"casts_shadows",a.m_rendering_attributes.m_bCastsShadows},{"receives_shadows",a.m_rendering_attributes.m_bReceivesShadows},
    {"object_frame",frame.IsValid()?J{{"origin",point_json(frame.origin)},{"x",vector_json(frame.xaxis)},{"y",vector_json(frame.yaxis)}}:J(nullptr)},
    {"section_attributes_source",static_cast<unsigned>(a.SectionAttributesSource())},{"linetype_scale",a.LinetypePatternScale()},
    {"custom_linetype_present",a.CustomLinetype()!=nullptr},{"custom_section_style_present",a.CustomSectionStyle()!=nullptr},
    {"hatch_background_fill",color_json(a.HatchBackgroundFillColor())},{"hatch_boundary_visible",a.HatchBoundaryVisible()},
    {"clipping_plane_label_style",static_cast<unsigned>(a.ClippingPlaneLabelStyle())},{"userdata",userdata}};
}
J attribute_preservation(const ON_3dmObjectAttributes& a,const J& userdata,int,unsigned) {
  const ON_3dmObjectAttributes defaults; auto actual=attr_values(a,userdata),baseline=attr_values(defaults,J::array());
  if(userdata.empty() && a.SizeOf()<=2*1024*1024) {
    auto normalized=a; normalized.m_uuid=defaults.m_uuid; normalized.m_name=defaults.m_name; normalized.m_layer_index=defaults.m_layer_index;
    normalized.SetMode(defaults.Mode()); normalized.SetVisible(defaults.IsVisible());
    // Color-from-object is represented directly by host RGBA. Normalize only
    // the supported color selectors; from-parent remains an uncovered field.
    if(a.ColorSource()==ON::color_from_layer||a.ColorSource()==ON::color_from_object) { normalized.SetColorSource(defaults.ColorSource()); normalized.m_color=defaults.m_color; }
    actual["opaque_native_extensions"]=J{{"sdk_default_comparison_equal",normalized==defaults}};
    baseline["opaque_native_extensions"]=J{{"sdk_default_comparison_equal",true}};
  } else actual["opaque_native_extensions"]=J{{"serialization_omitted",true},{"native_sizeof_bytes",a.SizeOf()}};
  return preservation(actual,baseline);
}
J layer_values(const ON_Layer& layer,const J& userdata) {
  J render=J::array(); material_references(render,layer.m_rendering_attributes);
  return J{{"native_material_index",layer.RenderMaterialIndex()},{"native_line_pattern_index",layer.LinetypeIndex()},
    {"plot_color",color_json(layer.m_plot_color)},{"plot_weight_mm",layer.m_plot_weight_mm},
    {"display_material_id",nullable_id(layer.m_display_material_id)},{"iges_level",layer.IgesLevel()},{"expanded",layer.m_bExpanded},
    {"persistent_visibility",layer.PersistentVisibility()},{"persistent_locking",layer.PersistentLocking()},
    {"per_viewport_settings",{{"present",layer.HasPerViewportSettings(ON_nil_uuid)},{"crc",layer.PerViewportSettingsCRC()}}},
    {"render_material_references",render},{"userdata",userdata}};
}
J layer_preservation(const ON_Layer& layer,const J& userdata,int version,unsigned ov) {
  const ON_Layer defaults; auto actual=layer_values(layer,userdata),baseline=layer_values(defaults,J::array());
  if(userdata.empty()&&layer.SizeOf()<=2*1024*1024) {
    auto normalized=layer; normalized.SetId(defaults.Id()); normalized.SetIndex(defaults.Index()); normalized.SetName(defaults.Name());
    normalized.SetParentLayerId(defaults.ParentLayerId()); normalized.SetVisible(defaults.IsVisible()); normalized.SetLocked(defaults.IsLocked()); normalized.SetColor(defaults.Color());
    // The fingerprint archive has no material/line-pattern tables or manifest. Referenced
    // indices are recorded separately by layer_values; clear them before standalone Write.
    normalized.SetRenderMaterialIndex(defaults.RenderMaterialIndex());
    normalized.SetLinetypeIndex(defaults.LinetypeIndex());
    actual["opaque_native_extensions"]=record_fingerprint(normalized,version,ov); baseline["opaque_native_extensions"]=record_fingerprint(defaults,version,ov);
  } else actual["opaque_native_extensions"]=J{{"serialization_omitted",true},{"native_sizeof_bytes",layer.SizeOf()}};
  return preservation(actual,baseline);
}
J definition_values(const ON_InstanceDefinition& d,const J& userdata) {
  return J{{"description",bounded_native_text(d.Description())},{"url",bounded_native_text(d.URL())},{"url_tag",bounded_native_text(d.URL_Tag())},
    {"native_definition_type",static_cast<unsigned>(d.InstanceDefinitionType())},{"linked_file_path",bounded_native_text(d.LinkedFilePath())},
    {"has_linked_component_settings",d.HasLinkedIdefReferenceComponentSettings()},{"skip_nested_linked_definitions",d.SkipNestedLinkedDefinitions()},
    {"linked_component_appearance",static_cast<unsigned>(d.LinkedComponentAppearance())},{"userdata",userdata}};
}
J definition_preservation(const ON_InstanceDefinition& d,const J& userdata,int version,unsigned ov) {
  const ON_InstanceDefinition defaults; auto actual=definition_values(d,userdata),baseline=definition_values(defaults,J::array());
  if(userdata.empty()&&d.SizeOf()<=2*1024*1024) {
    auto normalized=d; normalized.SetId(defaults.Id()); normalized.SetIndex(defaults.Index()); normalized.SetName(defaults.Name());
    normalized.ClearInstanceGeometryIdList(); normalized.ClearBoundingBox(); normalized.SetUnitSystem(defaults.UnitSystem());
    actual["opaque_native_extensions"]=record_fingerprint(normalized,version,ov); baseline["opaque_native_extensions"]=record_fingerprint(defaults,version,ov);
  } else actual["opaque_native_extensions"]=J{{"serialization_omitted",true},{"native_sizeof_bytes",d.SizeOf()}};
  return preservation(actual,baseline);
}
struct UnitProjectionError:std::runtime_error { using std::runtime_error::runtime_error; };
double scale_coordinate(double value,double factor) {
  const double scaled=value*factor; if(!std::isfinite(scaled)||(value!=0&&scaled==0))throw UnitProjectionError("source unit conversion overflow/underflow"); return scaled;
}
void scale_point(J& p,double scale) { for(auto& value:p)value=scale_coordinate(real(value),scale); }
// Extract native witness coordinates only. Rust validates the annotation,
// derives its pick geometry and creates the same extension as the CAD tools.
J annotation_witnesses(const ON_Annotation& a,double scale) {
  const auto& plane=a.Plane();
  ON_3dPoint anchor=plane.origin,p,q,center;
  J points=J::array();
  const auto point=[scale](const ON_3dPoint& v){ auto x=point_json(v);scale_point(x,scale);return x; };
  std::string kind;
  if(ON_Text::Cast(&a))kind="Text";
  else if(const auto* leader=ON_Leader::Cast(&a)) {
    const auto n=leader->PointCount();
    require(n>=2 && n<=max_records && leader->Point3d(0,p) && leader->Point3d(1,q)
            && leader->Point3d(static_cast<int>(n-1),anchor),"leader witnesses");
    points={point(p),point(q)};
    kind="Leader";
  }
  else if(const auto* linear=ON_DimLinear::Cast(&a)) {
    require(linear->Get3dPoints(&p,&q,nullptr,nullptr,nullptr,&anchor),"linear witnesses");
    points={point(p),point(q)};
    kind=a.Type()==ON::AnnotationType::Aligned?"Aligned":"Horizontal";
  } else if(const auto* angular=ON_DimAngular::Cast(&a)) {
    require(angular->Get3dPoints(&center,nullptr,nullptr,&p,&q,nullptr,&anchor),"angular witnesses");
    points={point(center),point(p),point(q)};
    kind="Angular";
  } else if(const auto* radial=ON_DimRadial::Cast(&a)) {
    require(radial->Get3dPoints(&center,&p,&anchor,nullptr),"radial witnesses");
    points={point(center),point(p)};
    kind=a.Type()==ON::AnnotationType::Diameter?"Diameter":"Radius";
  } else throw std::runtime_error("unsupported annotation family");
  const auto* dim=ON_Dimension::Cast(&a);
  const auto label=dim?ON_wString(dim->PlainUserText()):a.PlainText();
  return J{{"kind",kind},{"points",points},{"x",vector_json(plane.xaxis)},{"y",vector_json(plane.yaxis)},
           {"text_point",point(anchor)},{"text",bounded_native_text(label)}};
}
void curve_to_mm(J& curve,double scale) {
  const auto tag=curve.begin().key(); auto& c=curve.begin().value();
  if(tag=="Line") { scale_point(c["start"],scale); scale_point(c["end"],scale); }
  else if(tag=="Circle") { scale_point(c["center"],scale); const double radius=scale_coordinate(real(c["radius"]),scale); require(radius>0,"circle source scale"); c["radius"]=radius; }
  else if(tag=="Nurbs")for(auto& p:c["poles"])scale_point(p,scale);
  else if(tag=="Polycurve")for(auto& segment:c["segments"])curve_to_mm(segment,scale);
}
void geometry_to_mm(J& geometry,double scale) {
  const auto tag=geometry.begin().key(); auto& value=geometry.begin().value();
  if(tag=="Point")scale_point(value,scale);
  else if(tag=="Curve")curve_to_mm(value,scale);
  else if(tag=="Surface")for(auto& p:value["poles"])scale_point(p,scale);
  else if(tag=="Mesh")for(auto& p:value["vertices"])scale_point(p,scale);
  else if(tag=="Cloud")for(auto& p:value["points"])scale_point(p,scale);
  else if(tag=="Hatch") {
    for(auto& p:value["display"]["vertices"])scale_point(p,scale);
    for(auto& loop:value["loops"])for(auto& p:loop)scale_point(p,scale);
  }
}
bool exact_curve_parameters(const ON_Curve& curve,size_t depth=0) {
  require(depth<=max_depth,"native source curve depth budget");
  if(const auto* poly=ON_PolyCurve::Cast(&curve)) {
    require(poly->Count()>0&&static_cast<size_t>(poly->Count())<=max_records,"native source polycurve segment budget");
    const double width=poly->SegmentDomain(0).Length();
    if(!std::isfinite(width)||width<=0)return false;
    for(int i=0;i<poly->Count();++i) {
      const auto* segment=poly->SegmentCurve(i);const double actual=poly->SegmentDomain(i).Length();
      if(!segment || !std::isfinite(actual) || std::abs(actual-width)>8*std::numeric_limits<double>::epsilon()*std::max(actual,width) || !exact_curve_parameters(*segment,depth+1))return false;
    }
  }
  if(const auto* poly=ON_PolylineCurve::Cast(&curve)) {
    if(poly->PointCount()<2 || poly->m_t.Count()!=poly->PointCount())return false;
    const double width=poly->m_t[1]-poly->m_t[0];if(!std::isfinite(width)||width<=0)return false;
    for(int i=1;i+1<poly->PointCount();++i)if(poly->m_t[i+1]-poly->m_t[i]!=width)return false;
  }
  return true;
}
size_t source_curve_points(const ON_Curve& curve,size_t depth=0) {
  require(depth<=max_depth,"source curve point depth budget");
  if(const auto* n=ON_NurbsCurve::Cast(&curve)) { require(n->CVCount()>=0&&static_cast<size_t>(n->CVCount())<=max_array,"source curve point budget"); return static_cast<size_t>(n->CVCount()); }
  if(const auto* poly=ON_PolyCurve::Cast(&curve)) {
    require(poly->Count()>=0&&static_cast<size_t>(poly->Count())<=max_records,"source curve segment budget"); size_t total=0;
    for(int i=0;i<poly->Count();++i) { const auto* segment=poly->SegmentCurve(i); require(segment,"source missing curve segment"); const auto n=source_curve_points(*segment,depth+1); require(n<=max_array-total,"source polycurve point budget"); total+=n; } return total;
  }
  if(const auto* poly=ON_PolylineCurve::Cast(&curve)) { require(poly->PointCount()>=0&&static_cast<size_t>(poly->PointCount())<=max_array,"source polyline point budget"); return static_cast<size_t>(poly->PointCount()); }
  return ON_LineCurve::Cast(&curve)?2:0;
}
void source_output_tree(const J& value,size_t& nodes,size_t depth=0) {
  require(++nodes<=max_inventory_nodes&&depth<=max_depth,"source inventory node/depth budget");
  if(value.is_number_float())require(std::isfinite(value.get<double>()),"nonfinite source inventory field");
  else if(value.is_string()) { const auto& s=value.get_ref<const std::string&>(); require(s.size()<=max_packet_bytes&&s.find('\0')==std::string::npos,"source inventory string budget/NUL"); }
  else if(value.is_structured()) { require(value.size()<=max_array,"source inventory container budget"); for(const auto& item:value)source_output_tree(item,nodes,depth+1); }
}
struct MissingUnits { int mask; };

// Enumerate the active SDK control net directly. A display mesh would split
// sharp vertices or turn n-gons into triangles, changing editable topology.
J subd_control_net(const ON_SubD& subd,J& tags,bool& subdivided) {
  require(subd.VertexCount()>0 && subd.VertexCount()<=max_array && subd.FaceCount()>0
          && subd.FaceCount()<=max_array && subd.EdgeCount()<=max_array,"SubD control net budget");
  J vertices=J::array(),faces=J::array(),creases=J::array(),corners=J::array();
  std::map<const ON_SubDVertex*,unsigned> ids;
  auto vit=subd.VertexIterator();
  for(auto v=vit.FirstVertex();v;v=vit.NextVertex()) {
    const auto i=static_cast<unsigned>(vertices.size());
    require(i<subd.VertexCount() && ids.emplace(v,i).second,"invalid SubD vertex");
    vertices.push_back(point_json(v->ControlNetPoint()));
    if(v->IsCorner())corners.push_back(i);
  }
  auto index=[&](const ON_SubDVertex* v) {
    const auto it=ids.find(v); require(it!=ids.end(),"unknown SubD control vertex"); return it->second;
  };
  auto fit=subd.FaceIterator();
  size_t corners_count=0;
  for(auto f=fit.FirstFace();f;f=fit.NextFace()) {
    const unsigned n=f->EdgeCount();
    if(n>4) {
      // Lamynus's cage mesh accepts triangles and quads. One Catmull-Clark
      // refinement converts every n-gon to quads without a fan diagonal.
      require(!subdivided && subd.GlobalSubdivideQuadCount()<=max_array/4,"SubD n-gon refinement budget");
      ON_SubD refined(subd);
      require(refined.GlobalSubdivide(),"SubD n-gon refinement failed");
      subdivided=true;
      return subd_control_net(refined,tags,subdivided);
    }
    require(n>=3 && n<=1024 && faces.size()<subd.FaceCount() && (corners_count+=n)<=4*max_array,"SubD polygon budget");
    J face=J::array();
    for(unsigned i=0;i<n;++i)face.push_back(index(f->Vertex(i)));
    faces.push_back(std::move(face));
  }
  require(vertices.size()==subd.VertexCount() && faces.size()==subd.FaceCount(),"incomplete SubD control net");
  auto eit=subd.EdgeIterator();
  unsigned edges=0;
  for(auto e=eit.FirstEdge();e;e=eit.NextEdge()) {
    require(++edges<=subd.EdgeCount(),"SubD edge budget");
    if(e->IsCrease())creases.push_back(J::array({index(e->Vertex(0)),index(e->Vertex(1))}));
    else require(!e->IsSharp(),"variable edge sharpness requires display fallback");
  }
  require(edges==subd.EdgeCount(),"incomplete SubD edge set");
  tags=J{{"creases",std::move(creases)},{"corners",std::move(corners)}};
  return J{{"Mesh",{{"vertices",std::move(vertices)},{"faces",std::move(faces)},{"normals",J::array()},{"colors",J::array()}}}};
}

J clip_settings(const ON_ClippingPlane& cp,double scale) {
  auto uuids=[](const ON_UuidList* list) {
    ON_SimpleArray<ON_UUID> ids; if(list)list->GetUuids(ids);
    require(static_cast<size_t>(ids.Count())<=max_records,"clip selection count");
    J out=J::array(); for(int i=0;i<ids.Count();++i)out.push_back(id_string(ids[i]));return out;
  };
  J layers=J::array();
  if(const auto* indices=cp.LayerClipParticipationList()) {
    require(static_cast<size_t>(indices->Count())<=max_records,"clip layer count");
    for(int i=0;i<indices->Count();++i)layers.push_back((*indices)[i]);
  }
  auto origin=point_json(cp.m_plane.origin); scale_point(origin,scale);
  return J{{"source_plane",id_string(cp.m_plane_id)},{"origin_mm",origin},{"normal",vector_json(cp.m_plane.zaxis)},
    {"enabled",cp.m_bEnabled},{"depth_mm",cp.DepthEnabled()?J(cp.Depth()*scale):J(nullptr)},
    {"viewports",uuids(&cp.m_viewport_ids)},{"selective",cp.ParticipationListsEnabled()},
    {"exclude",cp.ClipParticipationListsAreExclusionLists()},{"objects",uuids(cp.ObjectClipParticipationList())},
    {"layers",std::move(layers)}};
}
J section_settings(const ON_SectionStyle& style) {
  return J{{"hatch_index",style.HatchIndex()},{"hatch_scale",style.HatchScale()},
    {"hatch_rotation",style.HatchRotation()},{"boundary_visible",style.BoundaryVisible()},
    {"boundary_width_scale",style.BoundaryWidthScale()},{"background_fill",static_cast<unsigned>(style.BackgroundFillMode())}};
}
struct SourceInventory {
  J result{{"schema_version",2},{"status","source_inventoried"},{"complete_read",false},
    {"table_receipts",J::array()},{"components",J::array()},{"objects",J::array()},
    {"layers",J::array()},{"definitions",J::array()},{"user_tables",J::array()},{"diagnostics",J::array()}};
  size_t records=0,points=0; uintmax_t native_bytes=0;
  std::set<std::string> ids;
  std::map<std::pair<std::string,int>,std::string> indexes;
  std::map<std::string,std::string> types;
  std::map<std::string,std::string> member_owners;
  const J* resolution=nullptr; int archive_version=50; unsigned opennurbs_version=ON::Version();
  bool units_resolved=false; double scale=1;
  explicit SourceInventory(const J* requested=nullptr):resolution(requested) {}
  bool geometry_mode=false;
  double model_tolerance=0;
  std::map<std::string,ON_BoundingBox> definition_bounds;
  bool projecting() const { return resolution!=nullptr; }
  void configure_units() {
    if(projecting()) {
      result["schema_version"]=3; result["status"]="source_projected"; result["decoder_policy"]="lamynus-source-projection-v1";
      const bool model=result["units"]["model"]["requires_resolution"].get<bool>() && (*resolution)["model_mm_per_unit"].is_null();
      const bool page=result["units"]["page"]["requires_resolution"].get<bool>() && (*resolution)["page_mm_per_unit"].is_null();
      if(model||page)throw MissingUnits{(model?1:0)|(page?2:0)};
      result["unit_resolution"]=J{{"model",resolved_unit(result["units"]["model"],(*resolution)["model_mm_per_unit"],true)},
        {"page",resolved_unit(result["units"]["page"],(*resolution)["page_mm_per_unit"],true)},{"definitions",J::object()}};
      units_resolved=true; scale=real(result["unit_resolution"]["model"]["millimeters_per_unit"]);
    } else {
      units_resolved=!result["units"]["model"]["requires_resolution"].get<bool>();
      if(units_resolved)scale=real(result["units"]["model"]["millimeters_per_unit"]);
    }
  }
  void admit(const ON_Object& o) {
    require(++records<=max_records&&++source_record_count<=max_records,"source aggregate record budget");
    const auto bytes=static_cast<uintmax_t>(o.SizeOf()); require(bytes<=(geometry_mode?projection_output_limit:max_archive_bytes)-native_bytes,"source native decoded-size budget"); native_bytes+=bytes;
  }
  void identity(const std::string& type,ON_UUID id,int index) {
    require(!ON_UuidIsNil(id),"nil source component UUID"); const auto s=id_string(id);
    require(ids.insert(s).second,"duplicate source component UUID"); types.emplace(s,type);
    if(index>=0)require(indexes.emplace(std::make_pair(type,index),s).second,"duplicate source component index");
  }
  J component(const ON_ModelComponent& c) {
    admit(c); const auto type=component_type(c.ComponentType()); identity(type,c.Id(),c.Index());
    J item{{"component_type",type},{"id",id_string(c.Id())},{"native_index",c.Index()==ON_UNSET_INT_INDEX?J(nullptr):J(c.Index())},
      {"name",bounded_native_text(c.Name())},{"native_kind",native_kind(c)},{"native_class_uuid",native_class(c)},
      {"relations",J::array()},{"userdata",native_userdata(c)},{"capability","retained_only"}};
    if(projecting()) { item["native_component_type"]=static_cast<unsigned>(c.ComponentType()); item["admission_required"]=true; }
    if(const auto* layer=ON_Layer::Cast(&c)) {
      if(!ON_UuidIsNil(layer->ParentLayerId()))item["relations"].push_back(reference("parent_layer",Type::Layer,layer->ParentLayerId()));
      item["relations"].push_back(reference("material",Type::RenderMaterial,ON_nil_uuid,layer->RenderMaterialIndex()));
      item["relations"].push_back(reference("line_pattern",Type::LinePattern,ON_nil_uuid,layer->LinetypeIndex()));
      material_references(item["relations"],layer->m_rendering_attributes);
      J layer_record{{"id",id_string(c.Id())},{"name",bounded_native_text(c.Name())},{"native_index",c.Index()},
        {"parent",nullable_id(layer->ParentLayerId())},{"visible",layer->IsVisible()},{"locked",layer->IsLocked()},
        {"color",color_json(layer->Color())},{"plot_color",color_json(layer->PlotColor())},{"plot_weight_mm",layer->PlotWeight()},{"relations",item["relations"]},{"userdata",item["userdata"]}};
      if(projecting()) { item["preservation"]=layer_preservation(*layer,item["userdata"],archive_version,opennurbs_version);
        layer_record["native_component_type"]=static_cast<unsigned>(c.ComponentType()); layer_record["admission_required"]=true; layer_record["preservation"]=item["preservation"]; }
      result["layers"].push_back(std::move(layer_record));
    } else if(const auto* pattern=ON_Linetype::Cast(&c)) {
      J segments=J::array(); for(int i=0;i<pattern->SegmentCount();++i) { const auto segment=pattern->Segment(i);
        segments.push_back(J{{"length_mm",segment.m_length},{"segment_type",static_cast<unsigned>(segment.m_seg_type)}}); }
      item["settings"]=J{{"segments",segments}};
    } else if(const auto* material=ON_Material::Cast(&c)) {
      item["settings"]=J{{"diffuse",color_json(material->Diffuse())}};
    } else if(const auto* light=ON_Light::Cast(&c)) {
      const auto location=light->Location(); const auto direction=light->Direction(); item["settings"]=J{{"style",static_cast<unsigned>(light->Style())},{"location",J::array({location.x,location.y,location.z})},{"direction",J::array({direction.x,direction.y,direction.z})},{"diffuse",color_json(light->Diffuse())},{"intensity",light->Intensity()}};
    } else if(const auto* hatch=ON_HatchPattern::Cast(&c)) {
      J lines=J::array(); for(int i=0;i<hatch->HatchLineCount();++i) { const auto* line=hatch->HatchLine(i); require(line,"hatch pattern line"); J dashes=J::array(); for(int d=0;d<line->DashCount();++d)dashes.push_back(line->Dash(d)); lines.push_back(J{{"angle_radians",line->AngleRadians()},{"base",J::array({line->Base().x,line->Base().y})},{"offset",J::array({line->Offset().x,line->Offset().y})},{"dashes",dashes}}); }
      item["settings"]=J{{"fill_type",static_cast<unsigned>(hatch->FillType())},{"lines",lines}};
    } else if(const auto* d=ON_InstanceDefinition::Cast(&c)) {
      if(geometry_mode)definition_bounds.emplace(id_string(c.Id()),d->BoundingBox());
      const auto& members=d->InstanceGeometryIdList(); require(static_cast<size_t>(members.Count())<=max_records,"source definition member budget");
      J member_ids=J::array(); for(int i=0;i<members.Count();++i) { require(!ON_UuidIsNil(members[i]),"nil source definition member"); const auto member=id_string(members[i]); member_ids.push_back(member); item["relations"].push_back(reference("definition_member",Type::ModelGeometry,members[i]));
        require(member_owners.emplace(member,id_string(c.Id())).second,"source member shared between definitions"); }
      J definition{{"id",id_string(c.Id())},{"label",bounded_native_text(c.Name())},{"members",member_ids},
        {"linked",d->IsLinkedType()},{"units",definition_units(d->UnitSystem())},{"relations",item["relations"]},{"userdata",item["userdata"]}};
      if(projecting()) {
        const auto id=id_string(c.Id()); const auto& explicit_definitions=(*resolution)["definition_mm_per_unit"];
        result["unit_resolution"]["definitions"][id]=resolved_unit(definition["units"],explicit_definitions.contains(id)?explicit_definitions[id]:J(nullptr),false);
        item["preservation"]=definition_preservation(*d,item["userdata"],archive_version,opennurbs_version);
        definition["native_component_type"]=static_cast<unsigned>(c.ComponentType()); definition["preservation"]=item["preservation"];
        const auto bbox=d->BoundingBox(); definition["native_bbox"]=bbox.IsValid()?J::array({point_json(bbox.m_min),point_json(bbox.m_max)}):J(nullptr);
      }
      result["definitions"].push_back(std::move(definition));
    } else if(const auto* section=ON_SectionStyle::Cast(&c)) {
      item["settings"]=section_settings(*section);
    } else if(const auto* style=ON_DimStyle::Cast(&c)) {
      if(!ON_UuidIsNil(style->ParentId()))item["relations"].push_back(reference("parent_dimension_style",Type::DimStyle,style->ParentId()));
      item["settings"]=J{{"text_height",style->TextHeight()},{"length_resolution",style->LengthResolution()}};
    } else if(const auto* history=ON_HistoryRecord::Cast(&c)) {
      ON_SimpleArray<ON_UUID> a,b; history->m_antecedents.GetUuids(a); history->m_descendants.GetUuids(b);
      require(static_cast<size_t>(a.Count()+b.Count())<=max_records,"source history relation budget");
      for(int i=0;i<a.Count();++i)item["relations"].push_back(reference("history_antecedent",Type::ModelGeometry,a[i]));
      for(int i=0;i<b.Count();++i)item["relations"].push_back(reference("history_descendant",Type::ModelGeometry,b[i]));
      item["opaque_history_values"]=true;
    } else if(const auto* material=ON_Material::Cast(&c)) {
      item["render_material_instance_id"]=nullable_id(material->RdkMaterialInstanceId());
      require(static_cast<size_t>(material->m_textures.Count())<=max_records,"source material texture budget");
      item["texture_count"]=material->m_textures.Count();
    }
    if(projecting()&&!item.contains("preservation")) {
      // Some table writers require full archive/table context. Never synthesize
      // a body by standalone Write() and mistake writer repairs for read truth.
      const J body{{"serialization_omitted",true},{"native_sizeof_bytes",c.SizeOf()},{"native_kind",native_kind(c)}};
      item["preservation"]=preservation(J{{"userdata",item["userdata"]},{"native_component_body",body}},J{{"userdata",J::array()}});
    }
    result["components"].push_back(item); return item;
  }
  void object(const ON_Object& object,const ON_3dmObjectAttributes& a,Type type) {
    admit(object);
    const bool invalid_brep=!object.IsValid();
    require(!invalid_brep || (geometry_mode && type==Type::ModelGeometry && ON_Brep::Cast(&object)),
            "invalid source native object");
    const auto type_name=component_type(type); identity(type_name,a.m_uuid,ON_UNSET_INT_INDEX);
    const auto* g=ON_Geometry::Cast(&object); J refs=J::array(); auto attrs=attribute_inventory(a,refs);
    J item{{"id",id_string(a.m_uuid)},{"label",bounded_native_text(a.m_name)},{"native_kind",native_kind(object)},
      {"native_class_uuid",native_class(object)},{"native_index",nullptr},{"is_definition_member",a.IsInstanceDefinitionObject()},
      {"capability","retained_only"},{"admission_required",true},{"geometry",nullptr},{"placement",nullptr},{"native_placement",matrix_json(ON_Xform::IdentityTransformation)},
      {"attributes",attrs},{"relations",refs},{"userdata",native_userdata(object)},{"channels",J::object()},
      {"unsupported_fields",J::array()},{"unrepresented_attributes",J::array({"material_source","native_material_index","groups","line_pattern_source","native_line_pattern_index",
        "viewport_id","space","display_order","plot_weight_mm","plot_color","plot_color_source","plot_weight_source","display_mode_overrides","render_material_references","texture_mapping_channels","userdata","independent_selectable"})},
      {"diagnostics",J::array()}};
    if(projecting()){item["owned_periodic_userdata_only"]=owned_periodic_userdata_only(object);item["owned_short_line_userdata_only"]=owned_short_line_userdata_only(object);}
    if(projecting()) { item["native_component_type"]=static_cast<unsigned>(type); item["preservation"]=attribute_preservation(a,attrs["userdata"],archive_version,opennurbs_version); }
    if(projecting() && archive_version>=80 && type==Type::ModelGeometry) {
      if(const auto* style=a.CustomSectionStyle())item["section_style"]=section_settings(*style);
      else if(archive_version>=90 && a.SectionStyleIndex()>=0) {
        for(const auto& c:result["components"]) {
          if(c["component_type"]=="SectionStyle" && c["native_index"]==a.SectionStyleIndex()) {
            item["section_style"]=c.at("settings");
            break;
          }
        }
      }
      if(item.contains("section_style"))
        item["diagnostics"].push_back("Source section style settings retained. Section hatch rendering is inactive.");
    }
    size_t n=0;
    if(const auto* mesh=ON_Mesh::Cast(g)) {
      n=static_cast<size_t>(mesh->VertexCount());
      item["channels"]=J{{"vertices",mesh->VertexCount()},{"faces",mesh->FaceCount()},{"normals",mesh->m_N.Count()},
        {"colors",mesh->m_C.Count()},{"face_normals",mesh->m_FN.Count()},{"texture_coordinates",mesh->m_T.Count()},
        {"surface_parameters",mesh->m_S.Count()},{"curvatures",mesh->m_K.Count()},{"ngons",mesh->NgonCount()}};
      for(const auto& channel:std::initializer_list<const char*>{"face_normals","texture_coordinates","surface_parameters","curvatures","ngons"})
        if(item["channels"][channel].get<int>()>0)item["unsupported_fields"].push_back(std::string("Mesh.")+channel);
    } else if(const auto* cloud=ON_PointCloud::Cast(g)) {
      n=static_cast<size_t>(cloud->m_P.Count()); item["channels"]=J{{"points",cloud->m_P.Count()},{"normals",cloud->m_N.Count()},
        {"colors",cloud->m_C.Count()},{"scalar_values",cloud->m_V.Count()},{"runtime_hidden",cloud->m_H.Count()},{"flags",cloud->m_flags}};
      if(cloud->m_V.Count()!=0)item["unsupported_fields"].push_back("Cloud.scalar_values");
      if(cloud->m_flags!=0)item["unsupported_fields"].push_back("Cloud.flags");
      item["diagnostics"].push_back("cloud hidden flags are runtime-only and absent from native 3DM");
    } else if(const auto* s=ON_NurbsSurface::Cast(g)) {
      require(s->CVCount(0)>0&&s->CVCount(1)>0&&static_cast<size_t>(s->CVCount(0))<=max_array/static_cast<size_t>(s->CVCount(1)),"source surface grid budget"); n=static_cast<size_t>(s->CVCount(0))*static_cast<size_t>(s->CVCount(1));
    } else if(const auto* c=ON_Curve::Cast(g))n=source_curve_points(*c);
    else if(ON_Point::Cast(g))n=1;
    // A model can have many small curves. Limit each array separately,
    // while reserving at least four inventory nodes per projected point.
    const auto point_budget=projecting()?max_inventory_nodes/4:max_array;
    require(n<=(geometry_mode && ON_Mesh::Cast(g)?projection_mesh_limit:max_array) && n<=point_budget-points,"source aggregate point budget"); points+=n;
    if(const auto* instance=ON_InstanceRef::Cast(g)) {
      ON_Xform placement=instance->m_xform;
      const auto bounds=definition_bounds.find(id_string(instance->m_instance_definition_uuid));
      if(geometry_mode && bounds!=definition_bounds.end() && bounds->second.IsValid()) {
        // The last row operates on definition coordinates before placement.
        const auto& box=bounds->second;
        const double epsilon=32*std::numeric_limits<double>::epsilon();
        double error=std::abs(placement[3][3]-1.0);
        bool changed=placement[3][3]!=1;
        for(int j=0;j<3;++j) {
          changed |= placement[3][j]!=0;
          error+=std::abs(placement[3][j])*std::max({1.0,std::abs(box.m_min[j]),std::abs(box.m_max[j])});
        }
        if(changed && error<=epsilon) {
          placement[3][0]=placement[3][1]=placement[3][2]=0;
          placement[3][3]=1;
          item["diagnostics"].push_back("Rounded instance matrix last row to affine. Original retained in source.");
        }
      }
      item["native_placement"]=matrix_json(placement);
      item["relations"].push_back(reference("instance_definition",Type::InstanceDefinition,instance->m_instance_definition_uuid));
    }
    if(const auto* annotation=ON_Annotation::Cast(g))item["relations"].push_back(reference("dimension_style",Type::DimStyle,annotation->DimensionStyleId()));
    if(const auto* hatch=ON_Hatch::Cast(g))item["relations"].push_back(reference("hatch_pattern",Type::HatchPattern,ON_nil_uuid,hatch->PatternIndex()));
    if(!item["userdata"].empty())item["unsupported_fields"].push_back("Geometry.userdata");
    if(a.m_space!=ON::model_space)item["diagnostics"].push_back("page-space entity is hosted as a model-space overlay; page layout is not modeled");
    double object_scale=scale; bool local_units_resolved=units_resolved; std::string definition;
    if(projecting() && a.m_space==ON::page_space)
      object_scale=real(result["unit_resolution"]["page"]["millimeters_per_unit"]);
    if(projecting()&&member_owners.contains(id_string(a.m_uuid))) {
      definition=member_owners.at(id_string(a.m_uuid)); const auto& local=result["unit_resolution"]["definitions"][definition];
      local_units_resolved=!local.is_null(); if(local_units_resolved)object_scale=real(local["millimeters_per_unit"]);
    }
    bool opaque_geometry_only=true;
    for(const auto& unsupported:item["unsupported_fields"])if(unsupported.get<std::string>()!="Geometry.userdata")opaque_geometry_only=false;
    if(!local_units_resolved)item["diagnostics"].push_back(projecting()?"definition units require explicit resolution before canonical geometry projection":"model units require explicit resolution before canonical geometry admission");
    else if(g && (opaque_geometry_only || (projecting() && ON_Mesh::Cast(g))
                  || (geometry_mode && ON_PointCloud::Cast(g))) && type==Type::ModelGeometry) {
      try {
        if(projecting()&&ON_InstanceRef::Cast(g))(void)matrix(item["native_placement"]);
        const auto* dot=geometry_mode?ON_TextDot::Cast(g):nullptr;
        const bool annotation=dot || (projecting() && ON_Annotation::Cast(g));
        const auto* detail=projecting()?ON_DetailView::Cast(g):nullptr;
        const bool surface_payload=ON_Surface::Cast(g) && !ON_NurbsSurface::Cast(g);
        bool reparameterized=false;
        const auto* clip=projecting()?ON_ClippingPlaneSurface::Cast(g):nullptr;
        const auto* subd=projecting()?ON_SubD::Cast(g):nullptr;
        J geometry=nullptr,tags=nullptr;
        if(invalid_brep) {
          const auto& b=*ON_Brep::Cast(g);
          // The binary BRep path scales its own display and payload. A
          // fallback Mesh is scaled once by geometry_to_mm below.
          if(definition.empty() && a.m_space==ON::model_space) {
            if(auto repaired=split_welded_boundary(b,model_tolerance)) {
              try {
                auto projected=geometry_inventory(*repaired,object_scale,nullptr,true,true);
                if(projected.contains("CompactBrep")) {
                  geometry=std::move(projected);
                  item["diagnostics"].push_back("Split welded boundary vertices on a copy of the open BRep. Original retained in source.");
                }
              } catch(const std::runtime_error&) { /* retain cached display below */ }
            }
          }
          if(geometry.is_null()) {
            require(b.m_F.Count()>0,"invalid BRep without faces");
            for(int i=0;i<b.m_F.Count();++i) {
              const auto* m=b.m_F[i].Mesh(ON::any_mesh);
              require(m && m->VertexCount()>0 && m->FaceCount()>0 && m->IsValid(),
                      "invalid BRep without complete valid cached meshes");
            }
            geometry=J{{"Mesh",brep_display_json(b)}};
          }
        } else if(geometry_mode && ON_Mesh::Cast(g)) {
          geometry["PackedMesh"]=packed_mesh(*ON_Mesh::Cast(g),object_scale);
        } else if(detail) {
          ON_NurbsCurve boundary(detail->m_boundary);
          require(boundary.ChangeDimension(3) && boundary.IsValid(),"invalid detail boundary");
          geometry=geometry_inventory(boundary);
        } else if(clip) {
          ON_NurbsSurface rectangle;
          require(clip->ON_PlaneSurface::GetNurbForm(rectangle)==1 && rectangle.IsValid(),"clipping rectangle unavailable");
          geometry=geometry_inventory(rectangle);
          geometry_to_mm(geometry,object_scale);
          tags=clip_settings(clip->m_clipping_plane,object_scale);
        } else if(subd) {
          try {
            bool subdivided=false;
            geometry=subd_control_net(*subd,tags,subdivided);
            if(subdivided)item["diagnostics"].push_back("SubD n-gons refined once to editable quads. Original cage retained in source.");
          }
          catch(const std::runtime_error& reason) {
            tags=nullptr; item["diagnostics"].push_back(reason.what());
            geometry=geometry_inventory(*g,object_scale);
          }
        } else if(!annotation)geometry=geometry_inventory(*g,object_scale,
            (geometry_mode || (projecting() && archive_version>=60)) ? &reparameterized : nullptr,projecting(),geometry_mode);
        if(dot) {
          auto anchor=point_json(dot->CenterPoint());
          scale_point(anchor,object_scale);
          auto label=bounded_native_text(ON_wString(dot->PrimaryText()));
          if(label.empty())label=bounded_native_text(ON_wString(dot->SecondaryText()));
          item["annotation"]=J{{"kind","Text"},{"points",J::array()},{"x",{1.,0.,0.}},{"y",{0.,1.,0.}},
                               {"text_point",std::move(anchor)},{"text",std::move(label)}};
          item["diagnostics"].push_back("TextDot projected as editable text at its center. Screen style and secondary text remain in source.");
        } else if(annotation)item["annotation"]=annotation_witnesses(*ON_Annotation::Cast(g),object_scale);
        else if(!surface_payload && !geometry.contains("PackedMesh"))geometry_to_mm(geometry,object_scale);
        if(const auto* cloud=geometry_mode?ON_PointCloud::Cast(g):nullptr; cloud && cloud->m_V.Count()) {
          if(cloud->m_V.Count()==cloud->m_P.Count()) {
            J values=J::array();
            values.get_ref<J::array_t&>().reserve(static_cast<size_t>(cloud->m_V.Count()));
            for(int i=0;i<cloud->m_V.Count();++i) {
              const double value=cloud->m_V[i];
              values.push_back(ON_IsValid(value)?J(value):J(nullptr));
            }
            item["cloud_values"]=std::move(values);
          } else item["diagnostics"].push_back("Unmatched point cloud scalars retained in source only.");
        }
        auto placement=item["native_placement"];
        if(projecting())if(const auto* instance=ON_InstanceRef::Cast(g)) {
          const auto target=id_string(instance->m_instance_definition_uuid);
          require(result["unit_resolution"]["definitions"].contains(target),"source instance missing definition resolution");
          const auto& resolved=result["unit_resolution"]["definitions"][target]; require(!resolved.is_null(),"instance target definition units require explicit resolution");
          const double ratio=object_scale/real(resolved["millimeters_per_unit"]);
          if(!std::isfinite(ratio)||ratio<=0)throw UnitProjectionError("source definition unit ratio overflow/underflow");
          for(int i=0;i<3;++i)for(int k=0;k<3;++k)placement[i][k]=scale_coordinate(real(placement[i][k]),ratio);
        }
        for(int i=0;i<3;++i)placement[i][3]=scale_coordinate(real(placement[i][3]),object_scale);
        if(projecting()&&ON_InstanceRef::Cast(g)) {
          try { (void)matrix(placement); }
          catch(const std::runtime_error&) { throw UnitProjectionError("source canonical instance transform overflow/underflow"); }
        }
        item["geometry"]=std::move(geometry); item["placement"]=std::move(placement); item["capability"]="geometry_projection_exact";
        if(annotation)item["capability"]="annotation_witnesses";
        if(annotation && ON_Leader::Cast(g))
          item["diagnostics"].push_back("Leader uses the first bend and text anchor. Other bends remain in the source.");
        if(detail) {
          item["capability"]="detail_boundary";
          item["diagnostics"].push_back("Detail viewport imported as a page boundary curve. Live page layout remains in the source.");
        }
        if(reparameterized) {
          item["capability"]="reparameterized_curve";
          item["diagnostics"].push_back("NURBS curve preserves the locus but its parameterization changed. Original retained in source.");
        }
        if(clip) {
          item["capability"]="clip_surface";
          item["clip"]=std::move(tags);
          item["diagnostics"].push_back("Clipping plane imported as an editable rectangular surface with source settings. Assigned model planes clip this import in Lamynus model views.");
        } else if(subd && !tags.is_null()) {
          item["capability"]="subd_control_net";
          item["subd"]=std::move(tags);
          item["diagnostics"].push_back("SubD imported as an editable Lamynus control cage. Smooth display can differ from Rhino.");
        } else if(ON_Brep::Cast(g) && item["geometry"].contains("Mesh")) {
          item["capability"]="display_mesh";
          item["diagnostics"].push_back(invalid_brep ? "Invalid source BRep. Displaying complete cached mesh. Original retained in source." : "Scaled BRep failed validation. Displaying the scaled cached mesh. Original retained in source.");
        } else if(ON_SubD::Cast(g)) {
          item["capability"]="display_mesh";
          item["diagnostics"].push_back("SubD shown as an approximate mesh; original SubD retained in source");
        }
        item["projection_units_basis"]=projecting()?(definition.empty()?(a.m_space==ON::page_space?"resolved_page_units_to_canonical_mm":"resolved_model_units_to_canonical_mm"):"resolved_definition_units_to_canonical_mm"):"archive_model_units_to_canonical_mm";
        if(!item["userdata"].empty())item["diagnostics"].push_back(item.value("owned_periodic_userdata_only",false)?"Lamynus periodic outer-knot userdata is decoded; original source remains retained":item.value("owned_short_line_userdata_only",false)?"Lamynus short-line userdata is decoded; original source remains retained":"native geometry userdata is retained in source and omitted from the host representation");
      } catch(const UnitProjectionError& error) { if(projecting())throw; item["diagnostics"].push_back(error.what()); }
      catch(const std::runtime_error& error) { item["diagnostics"].push_back(error.what()); }
    }
    if(type==Type::RenderLight) {
      if(projecting()) {
        const auto* light=ON_Light::Cast(g);
        require(light!=nullptr,"invalid render light");
        auto location=point_json(light->Location());
        scale_point(location,scale);
        item["light_settings"]=J{{"style",static_cast<unsigned>(light->Style())},
          {"location",location},{"direction",vector_json(light->Direction())},
          {"diffuse",color_json(light->Diffuse())},{"intensity",light->Intensity()}};
      }
      item["component_type"]=type_name; result["components"].push_back(std::move(item));
    }
    else result["objects"].push_back(std::move(item));
  }
  void resolve_refs(J& refs) {
    for(auto& r:refs) {
      const auto type=r["component_type"].get<std::string>();
      if(!r["id"].is_null()) {
        const auto id=r["id"].get<std::string>();
        // System hatch patterns live in the SDK, not in the archive's
        // component table. Keep their negative index and never manufacture
        // a source binding for an unknown UUID.
        if(type=="HatchPattern" && r["role"]=="current_hatch_pattern" && !types.contains(id)) {
          for(const auto* system : {&ON_HatchPattern::Solid,&ON_HatchPattern::Hatch1,
              &ON_HatchPattern::Hatch2,&ON_HatchPattern::Hatch3,&ON_HatchPattern::HatchDash,
              &ON_HatchPattern::Grid,&ON_HatchPattern::Grid60,&ON_HatchPattern::Plus,&ON_HatchPattern::Squares}) {
            if(id==id_string(system->Id())) {
              r["id"]=nullptr; r["native_index"]=system->Index(); r["scope"]="system_or_unset";
              break;
            }
          }
          if(r["id"].is_null())continue;
        }
        if(!types.contains(id) || types.at(id)!=type)
          throw std::runtime_error("source missing or wrong-type UUID reference: "+text(r["role"])+" "+id);
        r["scope"]="source";
      } else if(!r["native_index"].is_null() && r["native_index"].get<int>()>=0) {
        const auto key=std::make_pair(type,r["native_index"].get<int>());
        // Old v5 writers stored index 0 in settings even with an empty
        // dimension style table. Never repair actual object references here.
        if(projecting() && archive_version==50 && r["role"]=="current_dimension_style"
           && type=="DimStyle" && key.second==0 && !indexes.contains(key)
           && std::none_of(types.begin(),types.end(),[](const auto& v){return v.second=="DimStyle";})) {
          r["native_index"]=nullptr; r["scope"]="system_or_unset";
          result["diagnostics"].push_back("Missing default dimension style table. Source index 0 retained only in the original.");
          continue;
        }
        if(!indexes.contains(key))throw std::runtime_error("source missing index dependency: "+text(r["role"])+" "+type+" "+std::to_string(key.second));
        r["id"]=indexes.at(key); r["scope"]="source";
      } else r["scope"]="system_or_unset";
    }
  }
  void finish_graph() {
    if(projecting())for(auto entry=(*resolution)["definition_mm_per_unit"].begin();entry!=(*resolution)["definition_mm_per_unit"].end();++entry)
      require(result["unit_resolution"]["definitions"].contains(entry.key()),"resolution references missing definition UUID");
    for(auto& table:std::initializer_list<const char*>{"components","objects","layers","definitions"})for(auto& item:result[table]) {
      if(geometry_mode && table==std::string("components")) {
        auto& refs=item["relations"];
        for(auto it=refs.begin();it!=refs.end();) {
          const auto& r=*it;
          if((r["role"]=="history_antecedent" || r["role"]=="history_descendant")
             && r["id"].is_string() && !types.contains(r["id"].get<std::string>())) {
            result["diagnostics"].push_back("Unresolved history reference "+text(r["id"])+
              " retained in source only. Geometry imported without this history link.");
            it=refs.erase(it);
          } else ++it;
        }
      }
      resolve_refs(item["relations"]);
      if(item.contains("attributes"))for(const auto& r:item["relations"])if(r["role"]=="layer")item["attributes"]["layer"]=r["id"];
    }
    std::map<std::string,std::string> parents,members; std::map<std::string,std::vector<std::string>> children;
    for(const auto& l:result["layers"])parents.emplace(l["id"].get<std::string>(),l["parent"].is_null()?"":l["parent"].get<std::string>());
    for(const auto& [id,parent]:parents) { (void)parent; std::set<std::string> active; auto p=id; while(!p.empty()) { require(parents.contains(p)&&active.insert(p).second&&active.size()<=max_depth,"source layer dependency/cycle/depth"); p=parents.at(p); } }
    std::map<std::string,bool> definition_unit_mismatch;
    for(const auto& d:result["definitions"]) {
      const auto id=d["id"].get<std::string>(); children.emplace(id,std::vector<std::string>{});
      for(const auto& m:d["members"])require(members.emplace(m.get<std::string>(),id).second,"source member shared between definitions");
      definition_unit_mismatch[id]=projecting()
        ? d["linked"].get<bool>() || result["unit_resolution"]["definitions"][id].is_null()
        : d["linked"].get<bool>() || d["units"]["requires_resolution"].get<bool>() || !units_resolved
          || d["units"]["millimeters_per_unit"]!=result["units"]["model"]["millimeters_per_unit"];
    }
    std::set<std::string> observed;
    for(auto& o:result["objects"]) {
      const auto id=o["id"].get<std::string>(); require(o["is_definition_member"].get<bool>()==members.contains(id),"source definition membership/mode mismatch"); if(members.contains(id))observed.insert(id);
      for(const auto& r:o["relations"])if(r["role"]=="instance_definition") {
        if(members.contains(id))children.at(members.at(id)).push_back(r["id"].get<std::string>());
      }
    }
    require(observed.size()==members.size(),"source missing definition members");
    std::set<std::string> active; std::map<std::string,size_t> heights;
    std::function<size_t(const std::string&,size_t)> visit=[&](const std::string& id,size_t depth)->size_t {
      require(depth<=max_depth,"source definition depth budget"); if(heights.contains(id)) { require(heights.at(id)<=max_depth-depth,"source shared definition depth budget"); return heights.at(id); }
      require(active.insert(id).second,"source definition cycle"); size_t height=0; for(const auto& child:children.at(id))height=std::max(height,visit(child,depth+1)+1);
      require(height<=max_depth-depth,"source nested definition depth budget"); active.erase(id); heights.emplace(id,height); return height;
    };
    for(const auto& [id,child]:children) { (void)child; (void)visit(id,0); }
    std::map<std::string,const J*> objects;
    for(const auto& o:result["objects"])objects.emplace(o["id"].get<std::string>(),&o);
    std::map<std::string,J> readiness;
    std::function<J(const std::string&)> dependency=[&](const std::string& id)->J {
      if(readiness.contains(id))return readiness.at(id);
      std::set<std::string> retained,attributes,unit_requirements;
      if(definition_unit_mismatch.at(id))unit_requirements.insert(id);
      for(const auto& [member,owner]:members)if(owner==id) {
        const auto& object=*objects.at(member);
        if(object["capability"]!="geometry_projection_exact")retained.insert(member);
        if(!object["unrepresented_attributes"].empty() || !object["attributes"]["userdata"].empty())attributes.insert(member);
      }
      for(const auto& child:children.at(id)) {
        const auto nested=dependency(child);
        for(const auto& value:nested["retained_only_members"])retained.insert(value.get<std::string>());
        for(const auto& value:nested["attribute_admission_members"])attributes.insert(value.get<std::string>());
        for(const auto& value:nested["unit_policy_definitions"])unit_requirements.insert(value.get<std::string>());
      }
      J value{{"status","admission_required"},{"host_ready",false},{"retained_only_members",retained},
        {"attribute_admission_members",attributes},{"unit_policy_definitions",unit_requirements}};
      readiness.emplace(id,value); return value;
    };
    for(auto& d:result["definitions"]) { const auto id=d["id"].get<std::string>(); d["dependency_readiness"]=dependency(id); d["admission_required"]=true; }
    for(auto& o:result["objects"])for(const auto& r:o["relations"])if(r["role"]=="instance_definition") {
      const auto readiness_=dependency(r["id"].get<std::string>()); o["dependency_readiness"]=readiness_;
      if(projecting()&&!readiness_["unit_policy_definitions"].empty()) {
        o["geometry"]=nullptr; o["placement"]=nullptr; o["capability"]="retained_only";
        o["diagnostics"].push_back("instance definition closure has unresolved units or linked dependencies");
        o.erase("projection_units_basis");
      }
    }
  }
};
void table_receipt(SourceInventory& out,ON_BinaryArchive& archive,Table table,const char* name_,size_t decoded,bool derived=false) {
  const auto status=archive.Archive3dmTableStatus(table);
  require(status.m_table_type==table && status.m_state==ON_3dmArchiveTableStatus::TableState::Finished,"source incomplete archive table");
  require(status.m_crc_error_count==0&&status.m_recoverable_error_count==0&&status.m_critical_error_count==0,"source table CRC/recoverable/critical error");
  require(derived || status.m_item_count==decoded,"source skipped/converted table records");
  out.result["table_receipts"].push_back(J{{"table",name_},{"read_records",status.m_item_count},{"retained_records",derived?0:decoded},
    {"derived_records",derived?decoded:0},{"crc_errors",status.m_crc_error_count},{"recoverable_errors",status.m_recoverable_error_count},{"critical_errors",status.m_critical_error_count}});
}
template<class C,class Reader>void source_table(SourceInventory& out,ON_BinaryArchive& archive,Table table,const char* name_,
  bool (ON_BinaryArchive::*begin)(),Reader read,bool (ON_BinaryArchive::*end)()) {
  if(!archive.ArchiveContains3dmTable(table)) {
    out.result["table_receipts"].push_back(J{{"table",name_},{"present",false},{"read_records",0},{"retained_records",0},{"derived_records",0},{"crc_errors",0},{"recoverable_errors",0},{"critical_errors",0}}); return;
  }
  operation_record=std::string("source table ")+name_; require((archive.*begin)(),"source begin table"); size_t count_=0;
  std::vector<std::unique_ptr<C>> deferred_styles;
  for(;;) {
    C* pointer=nullptr; const int rc=read(archive,pointer); std::unique_ptr<C> item(pointer);
    if(rc==0) { require(!item,"source end table with record"); break; }
    require(rc==1&&item,"source failed/skipped native table record"); require(++count_<=max_records,"source table record budget");
    if(table==Table::dimension_style_table)deferred_styles.push_back(std::move(item));
    else out.component(*item);
  }
  require((archive.*end)(),"source end table");
  const auto final_status=archive.Archive3dmTableStatus(table);
  const bool derived=table==Table::dimension_style_table && final_status.m_item_count==0;
  if(derived)require(count_<=1,"source synthesized dimension style conversion requires explicit policy");
  else if(table==Table::dimension_style_table)for(const auto& style:deferred_styles)out.component(*style);
  table_receipt(out,archive,table,name_,count_,derived);
}
J source_settings(const ON_3dmSettings& s,int version,unsigned opennurbs_version) {
  ON_Write3dmBufferArchive serialized(0,2*1024*1024,version,opennurbs_version); require(s.Write(serialized),"bounded native settings serialization");
  require(static_cast<size_t>(s.m_views.Count()+s.m_named_views.Count()+s.m_named_cplanes.Count()+s.m_plugin_list.Count())<=max_records,"source settings record budget");
  J views=J::array(),named=J::array(),planes=J::array(),plugins=J::array();
  auto add_views=[](J& target,const ON_ClassArray<ON_3dmView>& source) { for(int i=0;i<source.Count();++i) {
    const auto& v=source[i]; target.push_back(J{{"id",nullable_id(v.m_vp.ViewportId())},{"name",bounded_native_text(v.m_name)},
      {"camera_location",point_json(v.m_vp.CameraLocation())},{"camera_direction",vector_json(v.m_vp.CameraDirection())},
      {"camera_up",vector_json(v.m_vp.CameraUp())},{"projection",static_cast<unsigned>(v.m_vp.Projection())}}); } };
  add_views(views,s.m_views); add_views(named,s.m_named_views);
  for(int i=0;i<s.m_named_cplanes.Count();++i) { const auto& p=s.m_named_cplanes[i]; planes.push_back(J{{"name",bounded_native_text(p.m_name)},
    {"origin",point_json(p.m_plane.origin)},{"x",vector_json(p.m_plane.xaxis)},{"y",vector_json(p.m_plane.yaxis)},{"grid_spacing",p.m_grid_spacing},{"snap_spacing",p.m_snap_spacing}}); }
  for(int i=0;i<s.m_plugin_list.Count();++i)plugins.push_back(J{{"id",nullable_id(s.m_plugin_list[i].m_plugin_id)}});
  return J{{"basepoint",point_json(s.m_model_basepoint)},{"model_url",bounded_native_text(s.m_model_URL)},
    {"active_view_id",nullable_id(s.m_active_view_id)},{"views",views},{"named_views",named},{"named_cplanes",planes},{"plugins",plugins},
    {"current_color",color_json(s.m_current_color)},{"current_color_source",static_cast<unsigned>(s.m_current_color_source)},
    {"wire_density",s.m_current_wire_density},{"linetype_display_scale",s.m_linetype_display_scale},
    {"relations",J::array({reference("current_layer",Type::Layer,s.CurrentLayerId(),s.CurrentLayerIndex()),
      reference("current_material",Type::RenderMaterial,s.CurrentMaterialId(),s.CurrentMaterialIndex()),
      reference("current_line_pattern",Type::LinePattern,s.CurrentLinePatternId(),s.CurrentLinePatternIndex()),
      reference("current_dimension_style",Type::DimStyle,s.CurrentDimensionStyleId(),s.CurrentDimensionStyleIndex()),
      reference("current_hatch_pattern",Type::HatchPattern,s.CurrentHatchPatternId())})},
    {"native_settings_serialization",{{"byte_length",serialized.SizeOfArchive()},{"sha1",hash_bytes(serialized.Buffer(),serialized.SizeOfArchive())}}},
    {"unrepresented_sections",J::array({"render_mesh","analysis_mesh","annotation","render_settings","grid_defaults","earth_anchor","io_settings","view_print_settings"})}};
}
J inventory_source(const std::filesystem::path& path,const J* resolution=nullptr,ON_ManifestMap* retained_reference_map=nullptr,FILE* retained_held_file=nullptr,bool geometry_mode=false) {
  const auto file_bytes=retained_held_file?static_cast<uintmax_t>(held_file_size(retained_held_file)):std::filesystem::file_size(path); require(file_bytes>0&&file_bytes<=(geometry_mode?projection_file_limit:max_archive_bytes),"source archive file-byte budget");
  source_record_count=0; const int initial_errors=ON_GetErrorCount(),initial_warnings=ON_GetWarningCount();
  SourceInventory out(resolution);out.geometry_mode=geometry_mode;auto owned_file=retained_held_file?std::unique_ptr<File>{}:std::make_unique<File>(path,resolution!=nullptr);
  auto* file=retained_held_file?retained_held_file:owned_file->value;
  require(std::fseek(file,0,SEEK_SET)==0,"source archive held-file rewind");
  // Geometry projection reads a bounded snapshot from the first hash pass.
  // Keep it alive through the SDK reader and rehash the held file at the end.
  // Low-memory readers can still stream from the locked file.
  std::unique_ptr<unsigned char[]> snapshot;
  if(geometry_mode && resolution && file_bytes>=1024*1024)
    snapshot.reset(new(std::nothrow) unsigned char[static_cast<size_t>(file_bytes)]);
  const auto source_hash=resolution?source_sha256(file,file_bytes,snapshot.get()):std::string();
  std::unique_ptr<ON_BinaryArchive> reader;
  if(snapshot)reader=std::make_unique<ON_Read3dmBufferArchive>(
      static_cast<size_t>(file_bytes),snapshot.get(),false,0,ON::Version()); // Read3dmProperties resets the SDK version from the file.
  else reader=std::make_unique<ON_BinaryFile>(ON::archive_mode::read3dm,file);
  auto& archive=*reader;
  archive.SetShouldSerializeUserDataDefault(true); int version=0; ON_String comment;
  operation_record="source start section"; require(archive.Read3dmStartSection(&version,comment),"source native start section");
  require(version>=2,"source archive version requires explicit legacy policy");
  if(resolution)require(version==50 || version==60 || version==70 || version==80 || version==90,
                        "unsupported 3DM archive version (expected Rhino 5-9)");
  table_receipt(out,archive,Table::start_section,"start_section",0);
  ON_3dmProperties properties; operation_record="source properties"; require(archive.Read3dmProperties(properties),"source native properties"); table_receipt(out,archive,Table::properties_table,"properties",0);
  ON_3dmSettings settings; operation_record="source settings"; require(archive.Read3dmSettings(settings),"source native settings"); table_receipt(out,archive,Table::settings_table,"settings",0);
  out.model_tolerance=settings.m_ModelUnitsAndTolerances.m_absolute_tolerance;
  out.result["units"]=J{{"model",native_units(settings.m_ModelUnitsAndTolerances)},{"page",native_units(settings.m_PageUnitsAndTolerances)}};
  out.configure_units();
  const unsigned ov=archive.ArchiveOpenNURBSVersion(); out.result["settings"]=source_settings(settings,version,ov);
  out.archive_version=version; out.opennurbs_version=ov;
#define LAMYNUS_SOURCE_TABLE(C,T,N,B,R,E) source_table<C>(out,archive,Table::T,N,&ON_BinaryArchive::B,[](ON_BinaryArchive& a,C*& p){return a.R(&p);},&ON_BinaryArchive::E)
  LAMYNUS_SOURCE_TABLE(ON_Bitmap,bitmap_table,"images",BeginRead3dmBitmapTable,Read3dmBitmap,EndRead3dmBitmapTable);
  LAMYNUS_SOURCE_TABLE(ON_TextureMapping,texture_mapping_table,"texture_mappings",BeginRead3dmTextureMappingTable,Read3dmTextureMapping,EndRead3dmTextureMappingTable);
  LAMYNUS_SOURCE_TABLE(ON_Material,material_table,"materials",BeginRead3dmMaterialTable,Read3dmMaterial,EndRead3dmMaterialTable);
  LAMYNUS_SOURCE_TABLE(ON_Linetype,linetype_table,"line_patterns",BeginRead3dmLinetypeTable,Read3dmLinetype,EndRead3dmLinetypeTable);
  LAMYNUS_SOURCE_TABLE(ON_Layer,layer_table,"layers",BeginRead3dmLayerTable,Read3dmLayer,EndRead3dmLayerTable);
  LAMYNUS_SOURCE_TABLE(ON_Group,group_table,"groups",BeginRead3dmGroupTable,Read3dmGroup,EndRead3dmGroupTable);
  LAMYNUS_SOURCE_TABLE(ON_DimStyle,dimension_style_table,"dimension_styles",BeginRead3dmDimStyleTable,Read3dmDimStyle,EndRead3dmDimStyleTable);
  const auto text_status=archive.Archive3dmTableStatus(Table::text_style_table); require(text_status.m_item_count<=max_records,"source text style record budget");
  for(unsigned i=0;i<text_status.m_item_count;++i) { const auto* style=archive.ArchiveTextStyleFromArchiveTextStyleIndex(static_cast<int>(i)); require(style,"source skipped text style record"); out.component(*style); }
  table_receipt(out,archive,Table::text_style_table,"text_styles",text_status.m_item_count);
#undef LAMYNUS_SOURCE_TABLE
  operation_record="source render lights"; require(archive.BeginRead3dmLightTable(),"source begin light table"); size_t lights=0;
  for(;;) { ON_Light* pointer=nullptr; ON_3dmObjectAttributes attrs; const int rc=archive.Read3dmLight(&pointer,&attrs); std::unique_ptr<ON_Light> light(pointer);
    if(rc==0) { require(!light,"source end light table record"); break; } require(rc==1&&light,"source failed/skipped light record"); out.object(*light,attrs,Type::RenderLight); ++lights; }
  require(archive.EndRead3dmLightTable(),"source end light table"); table_receipt(out,archive,Table::light_table,"lights",lights);
  source_table<ON_HatchPattern>(out,archive,Table::hatchpattern_table,"hatch_patterns",&ON_BinaryArchive::BeginRead3dmHatchPatternTable,[](ON_BinaryArchive& a,ON_HatchPattern*& p){return a.Read3dmHatchPattern(&p);},&ON_BinaryArchive::EndRead3dmHatchPatternTable);
  if(version>=90) {
    source_table<ON_SectionStyle>(out,archive,Table::section_style_table,"section_styles",&ON_BinaryArchive::BeginRead3dmSectionStyleTable,[](ON_BinaryArchive& a,ON_SectionStyle*& p){return a.Read3dmSectionStyle(p);},&ON_BinaryArchive::EndRead3dmSectionStyleTable);
    source_table<ON_Markup>(out,archive,Table::markup_table,"markups",&ON_BinaryArchive::BeginRead3dmMarkupTable,[](ON_BinaryArchive& a,ON_Markup*& p){return a.Read3dmMarkup(p);},&ON_BinaryArchive::EndRead3dmMarkupTable);
    source_table<ON_PageViewGroup>(out,archive,Table::pageview_group_table,"page_view_groups",&ON_BinaryArchive::BeginRead3dmPageViewGroupTable,[](ON_BinaryArchive& a,ON_PageViewGroup*& p){return a.Read3dmPageViewGroup(p);},&ON_BinaryArchive::EndRead3dmPageViewGroupTable);
  }
  source_table<ON_InstanceDefinition>(out,archive,Table::instance_definition_table,"instance_definitions",&ON_BinaryArchive::BeginRead3dmInstanceDefinitionTable,[](ON_BinaryArchive& a,ON_InstanceDefinition*& p){return a.Read3dmInstanceDefinition(&p);},&ON_BinaryArchive::EndRead3dmInstanceDefinitionTable);
  operation_record="source object table"; require(archive.BeginRead3dmObjectTable(),"source begin object table"); size_t objects=0;
  for(;;) {
    operation_record="source object record ordinal "+std::to_string(objects);
    ON_Object* pointer=nullptr; ON_3dmObjectAttributes attrs; const int rc=archive.Read3dmObject(&pointer,&attrs,0); std::unique_ptr<ON_Object> object(pointer);
    if(rc==0) { require(!object,"source end object table record"); break; }
    require(rc==1&&object,"source failed/skipped/unregistered native object record"); operation_record="source object "+id_string(attrs.m_uuid); out.object(*object,attrs,Type::ModelGeometry); ++objects;
  }
  require(archive.EndRead3dmObjectTable(),"source end object table"); table_receipt(out,archive,Table::object_table,"objects",objects);
  source_table<ON_HistoryRecord>(out,archive,Table::historyrecord_table,"history_records",&ON_BinaryArchive::BeginRead3dmHistoryRecordTable,[](ON_BinaryArchive& a,ON_HistoryRecord*& p){return a.Read3dmHistoryRecord(p);},&ON_BinaryArchive::EndRead3dmHistoryRecordTable);
  operation_record="source anonymous user tables"; size_t user_tables=0;
  for(;;) {
    ON__UINT32 tcode=0; ON__INT64 length=0; require(archive.PeekAt3dmBigChunkType(&tcode,&length),"source missing archive end mark"); if(tcode!=TCODE_USER_TABLE)break;
    require(++user_tables<=max_records&&++out.records<=max_records&&++source_record_count<=max_records,"source aggregate user table record budget"); ON_UUID application=ON_nil_uuid; bool goo=false; int uv=0; unsigned uov=0;
    require(archive.BeginRead3dmUserTable(application,&goo,&uv,&uov),"source malformed user table header"); ON_3dmGoo data;
    require(archive.Read3dmAnonymousUserTable(uv,uov,data)&&data.m_value>=0,"source malformed anonymous user table");
    out.result["user_tables"].push_back(J{{"application_id",nullable_id(application)},{"archive_version",uv},{"opennurbs_version",uov},
      {"last_saved_as_goo",goo},{"byte_length",data.m_value},{"payload_sha1",hash_bytes(data.m_goo,static_cast<size_t>(data.m_value))},{"opaque_references",true}});
    require(archive.EndRead3dmUserTable(),"source end user table"); const auto status=archive.Archive3dmTableStatus(Table::user_table);
    require(status.m_crc_error_count==0&&status.m_recoverable_error_count==0&&status.m_critical_error_count==0,"source user table errors");
  }
  out.result["table_receipts"].push_back(J{{"table","user_tables"},{"read_records",user_tables},{"retained_records",user_tables},{"derived_records",0},{"crc_errors",0},{"recoverable_errors",0},{"critical_errors",0}});
  operation_record="source end mark"; size_t endmark_bytes=0; require(archive.Read3dmEndMark(&endmark_bytes),"source complete archive end mark required"); table_receipt(out,archive,Table::end_mark,"end_mark",0);
  const auto final_bytes=retained_held_file?static_cast<uintmax_t>(held_file_size(file)):std::filesystem::file_size(path);
  require(endmark_bytes==file_bytes&&archive.CurrentPosition()==file_bytes&&final_bytes==file_bytes,"source truncated/trailing/changed archive bytes");
  require(archive.BadCRCCount()==0&&archive.CriticalErrorCount()==0,"source native CRC/critical errors");
  require(ON_GetErrorCount()==initial_errors&&ON_GetWarningCount()==initial_warnings,"source native read warning/error or silent record repair");
  out.result["archive"]=J{{"version",version},{"opennurbs_version",ov},{"file_bytes",file_bytes},{"endmark_bytes",endmark_bytes},{"index_semantics","decoded_native"}};
  if(resolution) { operation_record="source held-byte SHA256 revalidation"; require(source_sha256(file,file_bytes)==source_hash,"source bytes changed during native read"); out.result["archive"]["source_sha256"]=source_hash; }
  out.finish_graph(); out.resolve_refs(out.result["settings"]["relations"]); out.result["complete_read"]=true;
  out.result["admission_required"]=true;
  size_t nodes=0; source_output_tree(out.result,nodes);
  if(retained_reference_map)*retained_reference_map=archive.ManifestMap();
  return std::move(out.result);
}
#include "retained_merge.hpp"
}
#ifdef _WIN32
int wmain(int argc, wchar_t** argv) {
#else
int main(int argc, char** argv) {
#endif
  try {
    require(argc>=2,"usage: lamynus-exchange-native --write packet.json private.3dm | --inspect model.3dm"); const auto mode = std::filesystem::path(argv[1]).string(); J result;
    if(mode=="--write") { require(argc==4,"--write requires packet and unique private output"); operation_record="packet preflight"; auto p=packet(std::filesystem::path(argv[2])); Library library; Writer writer; result=writer.write(p,std::filesystem::path(argv[3])); }
    else if(mode=="--expected-brep-fingerprints") { require(argc==3,"--expected-brep-fingerprints requires held packet"); operation_record="expected BRep packet"; const auto p=packet(std::filesystem::path(argv[2])); Library library; result=expected_brep_fingerprints(p); }
    else if(mode=="--inventory-source" || mode=="--inventory-matrix-gem") { require(argc==3,"source inventory requires archive"); operation_record="source archive"; Library library; matrix_gem_payloads=(mode=="--inventory-matrix-gem"); result=inventory_source(std::filesystem::path(argv[2])); }
    else if(mode=="--project-source" || mode=="--project-geometry") { require(argc==4,"--project-source requires held archive and resolution packet"); operation_record="source resolution preflight"; const auto resolution=source_resolution(std::filesystem::path(argv[3])); Library library; result=inventory_source(std::filesystem::path(argv[2]),&resolution,nullptr,nullptr,mode=="--project-geometry"); }
    else if(mode=="--prepare-retained-source") { require(argc==3,"--prepare-retained-source requires archive"); operation_record="retained source preparation"; Library library; result=prepare_retained_source(std::filesystem::path(argv[2])); }
    else if(mode=="--write-retained") { require(argc==4,"--write-retained requires strict request and exclusive private output"); operation_record="retained request"; Library library; result=write_retained(std::filesystem::path(argv[2]),std::filesystem::path(argv[3])); }
    else if(mode=="--inspect-retained-current") { require(argc==4,"--inspect-retained-current requires strict request and private output"); operation_record="cold retained current request"; Library library; result=inspect_retained_current(std::filesystem::path(argv[2]),std::filesystem::path(argv[3])); }
    else { require(mode=="--inspect" && argc==3,"unsupported command/options"); operation_record="inspect archive"; Library library; result=inspect(std::filesystem::path(argv[2])); }
    operation_record="serialize owned result"; const auto bytes=result.dump();
    require(bytes.size()<(mode=="--project-geometry"?projection_output_limit:mode=="--project-source"?max_archive_bytes:max_packet_bytes),"inventory stdout byte budget");
#ifdef _WIN32
    // Geometry replies contain escaped JSON and no literal line breaks.
    // Avoid per-byte newline translation for large packed binary channels.
    if(mode=="--project-geometry") {
      require(_setmode(_fileno(stdout),_O_BINARY)!=-1,"binary geometry pipe");
      require(std::fwrite(bytes.data(),1,bytes.size(),stdout)==bytes.size()
              && std::fwrite("\r\n",1,2,stdout)==2 && std::fflush(stdout)==0,"geometry pipe write");
      return 0;
    }
#endif
    std::cout<<bytes<<'\n'; return 0;
  } catch(const MissingUnits& units) {
    std::cerr<<"Lamynus native exchange: explicit model/page unit resolution required\n";
    return 40+units.mask;
  } catch(const std::bad_alloc&) { std::cerr<<"Lamynus native exchange ("<<operation_record<<"): allocation refused\n"; return 1; }
  catch(const std::exception& error) { std::cerr<<"Lamynus native exchange ("<<operation_record<<"): "<<error.what()<<'\n'; return 1; }
  catch(...) { std::cerr<<"Lamynus native exchange ("<<operation_record<<"): native exception\n"; return 2; }
}



























