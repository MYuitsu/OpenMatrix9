#include <QStatusBar>
#include "SnapQueryIndex.h"
#include "CoreSnaps.h"
#include "CoreSnapGeometry.h"
#include "RustBridge.h"
#include "CurveController.h"
#include <App/Application.h>
#include <App/Document.h>
#include <App/DocumentObject.h>
#include <App/PropertyGeo.h>
#include <App/ComplexGeoData.h>
#include <App/GeoFeatureGroupExtension.h>
#include <Gui/Application.h>
#include <Gui/Document.h>
#include <Gui/Control.h>
#include <Gui/Command.h>
#include <Gui/Action.h>
#include <Gui/MainWindow.h>
#include <QToolButton>
#include <QSignalBlocker>
#include <Gui/ViewProvider.h>
#include <Gui/View3DInventor.h>
#include <Gui/View3DInventorViewer.h>
#include <Inventor/SoRenderManager.h>
#include <Inventor/nodes/SoCamera.h>
#include <Base/Exception.h>
#include <limits>
#include <vector>
#include <unordered_set>
#include <utility>
namespace {
bool enabled=false;
unsigned int modeBit(const QString& id){
    if(id.compare("Osnap E",Qt::CaseInsensitive)==0)return 2;
    if(id.compare("Osnap M",Qt::CaseInsensitive)==0)return 4;
    if(id.compare("Osnap P",Qt::CaseInsensitive)==0)return 8;
    return 0;
}
auto preferences(){return App::GetApplication().GetParameterGroupByPath("User parameter:BaseApp/Preferences/Mod/Lamynus/Osnap");}
void syncAction(){
    for(const auto& entry:{std::pair{"Osnap E",2U},std::pair{"Osnap M",4U},std::pair{"Osnap P",8U}}){
        auto* command=Gui::Application::Instance->commandManager().getCommandByName(entry.first);
        if(command&&command->getAction())command->getAction()->setBlockedChecked((lamynus_snap_state()&entry.second)!=0);
    }
    if(auto* button=Gui::getMainWindow()->findChild<QToolButton*>("LamynusOsnapMaster")){
        const QSignalBlocker blocker(button);button->setChecked((lamynus_snap_state()&1U)!=0);button->setEnabled(enabled);
    }
}
void save(){preferences()->SetInt("State",static_cast<long>(lamynus_snap_state()));syncAction();}
}
namespace LamynusGui {
void CoreSnaps::activate(){enabled=true;if(!lamynus_snap_load(static_cast<unsigned int>(preferences()->GetInt("State",0))))lamynus_snap_load(0);syncAction();}
void CoreSnaps::deactivate(){enabled=false;clearTransient();syncAction();}
bool CoreSnaps::handles(std::size_t index){auto* id=lamynus_command_id(index);return id&&modeBit(QString::fromUtf8(id));}
bool CoreSnaps::available(){return enabled&&!Gui::Application::Instance->isClosing()&&lamynusAlterView(App::GetApplication().getActiveDocument());}
bool CoreSnaps::checked(std::size_t command){return handles(command)&&(lamynus_snap_state()&modeBit(QString::fromUtf8(lamynus_command_id(command))))!=0;}
bool CoreSnaps::execute(std::size_t command){if(!handles(command)||!available())return false;lamynus_snap_toggle(modeBit(QString::fromUtf8(lamynus_command_id(command))));save();return true;}
bool CoreSnaps::submit(const QString& text){
    const auto input=text.trimmed();
    if(input.left(5).compare("Osnap",Qt::CaseInsensitive)!=0||(input.size()>5&&!input[5].isSpace()))return false;
    if(!available()){CurveController::instance().setPrompt("Object snaps are unavailable in the current view");return true;}
    const auto effect=lamynus_snap_submit(input.toUtf8().constData());
    if(effect==1)save();
    else if(effect==2)syncAction();
    else if(effect==3)CurveController::instance().setPrompt("Osnap: End / Mid / Point, On / Off / Toggle, Once / Only <mode>, Suspend / Resume / Clear");
    return effect!=0;
}
void CoreSnaps::acceptedPoint(bool accepted){lamynus_snap_accept_point(accepted);}
void CoreSnaps::clearTransient(){lamynus_snap_transient_clear();}
bool CoreSnaps::pick(Gui::View3DInventor* view,const QPoint& pixel,Base::Vector3d& output){
    const auto state=lamynus_snap_effective_state();
    if(!enabled||!(state&1U)||!(state&14U)||!view)return false;
    try {
        SnapQuery query;query.cursor_px=pixel;query.modes=state&14U;
        const auto result=querySnapCandidates(view,query);
        if(!result.complete){
            Gui::getMainWindow()->statusBar()->showMessage(QString::fromStdString(result.reason)+"; choose manually or enter coordinates",2000);
            return false;
        }
        if(!result.picked)return false;
        output=result.point;return true;
    }catch(const std::exception& e){Gui::getMainWindow()->statusBar()->showMessage(QString::fromUtf8(e.what()),2000);return false;}
}
}
