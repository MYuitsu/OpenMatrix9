#include "Phase2Rust.h"
#include <array>
#include <cmath>
#include <iostream>
#include <limits>
static_assert(sizeof(void*)==8);
static_assert(sizeof(LamynusBasisInput)==96&&offsetof(LamynusBasisInput,poles)==16);
static_assert(sizeof(LamynusBasisOutput)==96&&offsetof(LamynusBasisOutput,last)==88);
static_assert(sizeof(LamynusWitnessInput)==40&&sizeof(LamynusWireInput)==40);
static_assert(sizeof(LamynusViewKey)==160&&sizeof(LamynusSnapRow)==40);
static_assert(sizeof(LamynusSnapLimits)==24&&sizeof(LamynusSnapPoint)==48&&sizeof(LamynusSnapResult)==72);
void require(bool value,const char* message){if(!value)throw std::runtime_error(message);}
int main(){try{
    std::array<double,9> poles{};std::array<double,3> weights{1,0.7,1};std::array<double,2> knots{0,1},mults{3,3};
    LamynusBasisInput basis{2,0,poles.data(),poles.size(),weights.data(),weights.size(),knots.data(),knots.size(),mults.data(),mults.size(),0,1};
    require(lamynus_phase2_basis_validate(&basis),"C++ basis layout does not match Rust");basis.degree=2.5;require(!lamynus_phase2_basis_validate(&basis),"Fractional degree was truncated");basis.degree=2;
    const std::string signature="native-ABI";LamynusWitnessInput witness{1,2,3,reinterpret_cast<const std::uint8_t*>(signature.data()),signature.size()};const auto h=lamynus_phase2_session_create(&witness,&basis);require(h!=0,"Cannot create Rust session");
    poles[0]=std::numeric_limits<double>::quiet_NaN();require(lamynus_phase2_session_check(h,&witness),"Caller mutation invalidated owned Rust copy");require(!lamynus_phase2_session_replace(h,&basis),"Invalid draft accepted");
    LamynusBasisOutput out{};require(!lamynus_phase2_session_copy(h,&out)&&out.poles_len==9,"Required output dimensions not reported");std::array<double,9> copied{};std::array<double,3> w{};std::array<double,2> k{},m{};out.poles=copied.data();out.weights=w.data();out.knots=k.data();out.multiplicities=m.data();require(lamynus_phase2_session_copy(h,&out)&&copied[0]==0&&w[1]==0.7,"C++ could not copy Rust-owned numeric output");++witness.generation;require(!lamynus_phase2_session_check(h,&witness),"Stale request accepted");lamynus_phase2_session_drop(h);require(!lamynus_phase2_session_check(h,&witness),"Dropped handle resurrected");
    const auto index=lamynus_phase2_snap_create();LamynusViewKey key{1,2,3,100,100,{}};require(lamynus_phase2_snap_begin(index,&key),"C++ view layout does not match Rust");LamynusSnapRow row{7,{0,0,10,10}};require(lamynus_phase2_snap_add(index,&row)&&lamynus_phase2_snap_finish(index),"Cannot publish numeric index");
    double cursor[2]={};LamynusSnapLimits limits{64,2048,8192};const auto query=lamynus_phase2_query_create(index,cursor,8,2,&limits);require(query!=0&&lamynus_phase2_query_budget(query,7,2)==2048,"Rust budget ABI mismatch");LamynusSnapPoint point{{2,3,4},{0,0,0.5}};require(lamynus_phase2_query_consume(query,7,2,&point,1,1,1),"C++ point layout mismatch");LamynusSnapResult result{};require(lamynus_phase2_query_finish(query,&result)&&result.complete&&result.picked&&result.point[2]==4,"C++ result layout/ranking mismatch");lamynus_phase2_query_drop(query);lamynus_phase2_snap_drop(index);
    std::cout<<"Rust phase2 native ABI ownership/layout/stale/numeric contracts PASS\n";return 0;
}catch(const std::exception& e){std::cerr<<e.what()<<'\n';return 1;}}
