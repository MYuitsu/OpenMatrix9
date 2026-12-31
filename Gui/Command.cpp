#include "ModelingCurveEditor.h"
#include "LayerDocumentAdapter.h"
#include "RustBridge.h"
#include "GumballController.h"
#include "CoreThreeDm.h"
#include "NativeCommands.h"
#include "CurveController.h"
#include "SurfaceController.h"
#include "EditController.h"
#include "HistoryController.h"
#include "CageController.h"
#include "HistoryFeature.h"
#include "BuilderHistory.h"
#include "CageFeature.h"
#include "SolidController.h"
#include "CoreWorkspace.h"
#include "CoreViewControls.h"
#include "CoreNotes.h"
#include "CorePictureFrame.h"
#include "CoreDistance.h"
#include "CoreSnaps.h"
#include "CoreKeyboard.h"
#include "CoreLayers.h"
#include <FCGlobal.h>
#include <Base/Console.h>
#include <Base/Interpreter.h>
#include <App/Application.h>
#include <App/Document.h>
#include <App/DocumentObject.h>
#include <Gui/Document.h>
#include <Gui/Selection/Selection.h>
#include <Gui/Application.h>
#include <Gui/Command.h>
#include <Gui/Action.h>
#include <Gui/Control.h>
#include <QApplication>
#include <QThread>
#include <QScopedValueRollback>
#include <set>
#include <string>
#include <tuple>
namespace {
bool dispatching=false;
using SelectionKeys=std::set<std::tuple<std::string,std::string,std::string>>;
SelectionKeys selectionKeys(const char* document) {
    SelectionKeys keys;
    for(const auto& sel:Gui::Selection().getSelection(document))
        keys.emplace(sel.DocName,sel.FeatName,sel.SubName?sel.SubName:"");
    return keys;
}
std::set<std::string> documents() {
    std::set<std::string> names;
    for(auto* doc:App::GetApplication().getDocuments())names.insert(doc->getName());
    return names;
}
class RustCommand final:public Gui::Command {
public:
    RustCommand(std::size_t i,const char* id):Gui::Command(id),index(i),ownedName(id) {
        sName=ownedName.c_str();
        sAppModule="Lamynus";sGroup="Lamynus";sMenuText=lamynus_command_menu_text(i);sToolTipText=lamynus_command_tooltip(i);sStatusTip=sToolTipText;sWhatsThis=sToolTipText;sPixmap="";
        if(const auto exchange=lamynus_3dm_operation(i))sPixmap=exchange==1?"Std_Import":"Std_Export";
        for(std::size_t key=0;key<lamynus_keyboard_count();++key)if(std::string(id)==lamynus_keyboard_target(key)){accelerator=lamynus_keyboard_key(key);sAccel=accelerator.c_str();break;}
        const auto permissions=lamynus_command_permissions(i);
        // The dispatched host command owns its transaction, including Undo/Redo.
        eType=NoTransaction;
        if(permissions&1U)eType|=AlterDoc;
        if(permissions&2U)eType|=Alter3DView;
        if(permissions&4U)eType|=AlterSelection;
    }
    const char* className() const override{return "LamynusGui::RustCommand";}
    void activated(int) override{lamynus_sidebar_record_execution(index,lamynusExecuteNativeCommand(index));}
    bool isActive() override{if(_pcAction){if(LamynusGui::GumballController::handles(index))_pcAction->setBlockedChecked(LamynusGui::GumballController::checked(index));if(LamynusGui::CoreSnaps::handles(index))_pcAction->setBlockedChecked(LamynusGui::CoreSnaps::checked(index));if(LamynusGui::CoreKeyboard::handles(index))_pcAction->setBlockedChecked(LamynusGui::CoreKeyboard::checked(index));}return lamynusNativeCommandAvailable(index);}
    Gui::Action* createAction() override{auto* action=Gui::Command::createAction();if(LamynusGui::CoreSnaps::handles(index)||std::string(lamynus_command_id(index))=="Ortho"||std::string(lamynus_command_id(index))=="LAMYNUS_Gumball")action->setCheckable(true);return action;}
private:std::size_t index;std::string ownedName,accelerator;
};
}
bool lamynusNativeCommandAvailable(std::size_t index) {
    if(!Gui::Application::Instance || !qApp || QThread::currentThread()!=qApp->thread())return false;
    if(LamynusGui::GumballController::handles(index))return LamynusGui::GumballController::instance().available(index);
    const char* nativeId=lamynus_command_native_id(index);
    if(((lamynus_command_permissions(index)&1U)&&(!nativeId||std::string(nativeId)=="Std_Delete"))&&!LamynusGui::CoreLayers::selectionEditable())return false;
    if(LamynusGui::HistoryController::handles(index))return LamynusGui::HistoryController::instance().available(index);
    if(LamynusGui::CageController::handles(index))return LamynusGui::CageController::instance().available(index);
    if(auto operation=lamynus_3dm_operation(index)) {
        auto* doc=App::GetApplication().getActiveDocument();auto* gui=Gui::Application::Instance->activeDocument();
        if(!doc||!gui||gui->getInEdit()||!lamynusAlterDocument(doc))return false;
        if(operation<3)return operation==1||Gui::Selection().hasSelection(doc->getName());
        Base::PyGILStateLocker lock;auto* module=PyImport_ImportModule("ThreeDmClipboard");
        auto* result=module?PyObject_CallMethod(module,"available","i",static_cast<int>(operation)):nullptr;
        Py_XDECREF(module);if(!result){PyErr_Clear();return false;}bool allowed=PyObject_IsTrue(result)==1;Py_DECREF(result);return allowed;
    }
    if(std::string(lamynus_command_id(index))=="PointsOn")return LamynusGui::modelingCurveEditorAvailable();
    if(LamynusGui::CoreKeyboard::handles(index))return LamynusGui::CoreKeyboard::instance().available(index);
    if(LamynusGui::CoreSnaps::handles(index))return LamynusGui::CoreSnaps::available();
    if(LamynusGui::CoreDistance::handles(index))return LamynusGui::CoreDistance::instance().available();
    if(LamynusGui::CorePictureFrame::handles(index))return LamynusGui::CorePictureFrame::instance().available();
    if(LamynusGui::CoreNotes::handles(index))return LamynusGui::CoreNotes::available(index);
    if(LamynusGui::SurfaceController::handles(index))return LamynusGui::SurfaceController::instance().available(index);
    if(LamynusGui::EditController::handles(index))return LamynusGui::EditController::instance().available(index);
    if(LamynusGui::SolidController::handles(index))return LamynusGui::SolidController::instance().available(index);
    if(LamynusGui::isCurveCommand(index))return LamynusGui::CurveController::instance().available(index);
    if(LamynusGui::CoreWorkspace::handles(index))return LamynusGui::CoreWorkspace::instance().available(index);
    if(LamynusGui::CoreViewControls::handles(index))return LamynusGui::CoreViewControls::instance().available(index);
    const char* native=lamynus_command_native_id(index);if(!native)return false;
    auto* doc=App::GetApplication().getActiveDocument();
    const std::string id=native;
    const auto permissions=lamynus_command_permissions(index);
    if((permissions&1U) && !lamynusAlterDocument(doc))return false;
    if((permissions&2U) && !lamynusAlterView(doc))return false;
    if((permissions&4U) && !lamynusAlterSelection(doc))return false;
    if(id=="LAMYNUS_SelectAllObjects" || id=="LAMYNUS_ClearSelection" || id=="Std_Delete" || id=="Std_ViewFitSelection") {
        if(!doc)return false;
        auto* guiDoc=Gui::Application::Instance->activeDocument();
        if(!guiDoc || guiDoc->getInEdit())return false;
        if(id=="LAMYNUS_SelectAllObjects" && doc->countObjects()==0)return false;
        if(id!="LAMYNUS_SelectAllObjects" && !Gui::Selection().hasSelection(doc->getName()))return false;
        if(id=="Std_Delete")for(const auto& sel:Gui::Selection().getCompleteSelection())if(sel.pDoc!=doc)return false;
        if(id=="LAMYNUS_ClearSelection" || id=="LAMYNUS_SelectAllObjects")return true;
    }
    auto* command=Gui::Application::Instance->commandManager().getCommandByName(native);
    return command && command->isActive();
}
bool lamynusExecuteNativeCommand(std::size_t index) {
    if(!lamynusNativeCommandAvailable(index))return false;
    if(std::string(lamynus_command_id(index))=="PointsOn")return LamynusGui::startModelingCurveEditor();
    if(LamynusGui::GumballController::handles(index))return LamynusGui::GumballController::instance().execute(index);
    if(LamynusGui::HistoryController::handles(index))return LamynusGui::HistoryController::instance().start(index);
    if(LamynusGui::CageController::handles(index))return LamynusGui::CageController::instance().start(index);
    if(LamynusGui::EditController::handles(index))return LamynusGui::EditController::instance().start(index);
    if(LamynusGui::SolidController::handles(index))return LamynusGui::SolidController::instance().start(index);
    if(LamynusGui::SurfaceController::handles(index))return LamynusGui::SurfaceController::instance().start(index);
    if(auto operation=lamynus_3dm_operation(index)) {
        if(!lamynusNativeCommandAvailable(index))return false;
    if(std::string(lamynus_command_id(index))=="PointsOn")return LamynusGui::startModelingCurveEditor();
        return executeThreeDm(operation);
    }
    if(LamynusGui::CoreKeyboard::handles(index))return LamynusGui::CoreKeyboard::instance().execute(index);
    if(LamynusGui::CoreSnaps::handles(index))return LamynusGui::CoreSnaps::execute(index);
    if(LamynusGui::CoreDistance::handles(index))return LamynusGui::CoreDistance::instance().start(index);
    if(LamynusGui::CorePictureFrame::handles(index))return LamynusGui::CorePictureFrame::instance().start(index);
    if(LamynusGui::CoreNotes::handles(index))return LamynusGui::CoreNotes::execute(index);
    if(LamynusGui::CoreViewControls::handles(index))return LamynusGui::CoreViewControls::instance().execute(index);
    if(LamynusGui::CoreWorkspace::handles(index))return LamynusGui::CoreWorkspace::instance().execute(index);
    if(LamynusGui::isCurveCommand(index)){LamynusGui::CurveController::instance().start(index);return false;} // Record successful history only on geometry commit.
    if(dispatching || !lamynusNativeCommandAvailable(index))return false;
    const std::string native=lamynus_command_native_id(index);
    auto before=documents();auto* doc=App::GetApplication().getActiveDocument();
    const std::string name=doc?doc->getName():"";
    bool saved=false;
    fastsignals::scoped_connection saveConnection(App::GetApplication().signalFinishSaveDocument.connect(
        [&saved,&name](const App::Document& document,const std::string&) {if(name==document.getName())saved=true;}));
    const int undos=doc?doc->getAvailableUndos():0,redos=doc?doc->getAvailableRedos():0;
    const int objects=doc?doc->countObjects():0;
    const auto selected=name.empty()?SelectionKeys{}:selectionKeys(name.c_str());
    QScopedValueRollback<bool> guard(dispatching,true);
    try {
        if(native=="LAMYNUS_SelectAllObjects") {
            Gui::Selection().clearSelection(name.c_str());
            if(auto* current=App::GetApplication().getDocument(name.c_str())) {
                std::vector<App::DocumentObject*> objects;
                for(auto* object:current->getObjects())if(LamynusGui::CoreLayers::objectEditable(object)&&!LamynusGui::isLayerStorageObject(object)&&!LamynusGui::CoreNotes::isStorageObject(object)&&!dynamic_cast<LamynusGui::HistorySettings*>(object)&&!LamynusGui::isBuilderStorageObject(object)&&!LamynusGui::isCageStorageObject(object))objects.push_back(object);
                Gui::Selection().setSelection(name.c_str(),objects);
            }
        }
        else if(native=="LAMYNUS_ClearSelection")Gui::Selection().clearSelection(name.c_str());
        else Gui::Application::Instance->commandManager().runCommandByName(native.c_str());
        // Reacquire by name after modal operations: a document may have closed.
        auto* after=name.empty()?nullptr:App::GetApplication().getDocument(name.c_str());
        unsigned int effects=documents()!=before?1U:0U;
        if(saved)effects|=2U;
        if(after) {
            if(after->getAvailableUndos()!=undos || after->getAvailableRedos()!=redos)effects|=4U;
            if(selectionKeys(name.c_str())!=selected)effects|=8U;
            if(after->countObjects()<objects)effects|=16U;
        }
        if(native.rfind("Std_View",0)==0)effects|=32U;
        return lamynus_command_success(index,effects);
    } catch(const std::exception& error) {Base::Console().error("Lamynus: %s\n",error.what());return false;}
      catch(...) {Base::Console().error("Lamynus: native command failed\n");return false;}
}
void CreateLamynusCommands() {
    auto& manager=Gui::Application::Instance->commandManager();
    for(std::size_t i=0;i<lamynus_command_count();++i){if(const char* id=lamynus_command_id(i);id && !manager.getCommandByName(id))manager.addCommand(new RustCommand(i,id));
        if(LamynusGui::GumballController::handles(i)){const auto alias=std::string("LAMYNUS_")+lamynus_command_icon(i);if(!manager.getCommandByName(alias.c_str()))manager.addCommand(new RustCommand(i,alias.c_str()));}
    }
}
