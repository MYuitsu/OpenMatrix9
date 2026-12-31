#include "Workbench.h"
#include "RustBridge.h"
#include "GumballController.h"
#include "MatrixSidebar.h"
#include "NativeCommands.h"
#include "CurveController.h"
#include "SurfaceController.h"
#include "EditController.h"
#include "SolidController.h"
#include "CoreWorkspace.h"
#include "CoreViewControls.h"
#include "CoreNotes.h"
#include "CorePictureFrame.h"
#include "CoreDistance.h"
#include "CoreSnaps.h"
#include "CoreKeyboard.h"
#include "CoreMouse.h"
#include <App/Application.h>
#include <Gui/MainWindow.h>
#include <QDir>

#include <Gui/MenuManager.h>
#include <Gui/ToolBarManager.h>


using namespace LamynusGui;


TYPESYSTEM_SOURCE(
    LamynusGui::Workbench,
    Gui::StdWorkbench
)


Workbench::Workbench() = default;

Workbench::~Workbench() = default;


void Workbench::activated()
{
    Gui::StdWorkbench::activated();

    lamynus_workbench_activated();
    if(!sidebar) {
        const QString root=qEnvironmentVariable("LAMYNUS_PLUGIN_ROOT");
        const QString resources=root.isEmpty()?QDir(QString::fromStdString(App::Application::getHomePath())).filePath("Mod/Lamynus/Resources"):QDir(root).filePath("Resources");
        sidebar=new MatrixSidebar(Gui::getMainWindow(),resources,{lamynusNativeCommandAvailable,lamynusExecuteNativeCommand});
    }
    static_cast<MatrixSidebar*>(sidebar.data())->activate();
    CurveController::instance().activate();
    SurfaceController::instance().activate();
    EditController::instance().activate();
    SolidController::instance().activate();
    CoreWorkspace::instance().activate();
    CoreViewControls::instance().activate();
    CoreNotes::activate();
    CorePictureFrame::instance().activate();
    CoreDistance::instance().activate();
    CoreSnaps::activate();
    CoreKeyboard::instance().activate();
    GumballController::instance().activate();
    CoreMouse::instance().activate();
}


void Workbench::deactivated()
{
    GumballController::instance().deactivate();
    SurfaceController::instance().deactivate();
    EditController::instance().deactivate();
    SolidController::instance().deactivate();
    CoreMouse::instance().deactivate();
    CoreKeyboard::instance().deactivate();
    CoreSnaps::deactivate();
    CoreDistance::instance().deactivate();
    CorePictureFrame::instance().deactivate();
    lamynus_workbench_deactivated();
    CoreNotes::deactivate();
    CoreViewControls::instance().deactivate();
    CoreWorkspace::instance().deactivate();
    CurveController::instance().deactivate();
    if(sidebar)static_cast<MatrixSidebar*>(sidebar.data())->deactivate();

    Gui::StdWorkbench::deactivated();
}


Gui::MenuItem* Workbench::setupMenuBar() const
{
    Gui::MenuItem* root =
        Gui::StdWorkbench::setupMenuBar();

    // Main Lamynus menu
    auto* openMatrixMenu =
        new Gui::MenuItem(root);

    openMatrixMenu->setCommand(
        "&Lamynus"
    );
    *openMatrixMenu << "Import3dm" << "Export3dm" << "Copy3dm" << "Paste3dm" << "ExportLayerSelection3dm" << "ExportSession3dm" << "CopySession3dm" << "Separator";
    auto* workspaceMenu=new Gui::MenuItem();workspaceMenu->setCommand("Workspace");
    for(std::size_t i=0;i<lamynus_workspace_command_count();++i)
        *workspaceMenu << lamynus_command_id(lamynus_workspace_command(i));
    *openMatrixMenu << workspaceMenu;
    auto* infoMenu=new Gui::MenuItem();infoMenu->setCommand("Info & Settings");
    *infoMenu << "LAMYNUS_Gumball" << "LAMYNUS_GumballAlignment" << "LAMYNUS_RelocateGumball" << "Separator" << "LAMYNUS_ProjectNotes" << "ViewportTabs" << "CommandHistory" << "Properties" << "F6";*openMatrixMenu << infoMenu;
    auto* snapMenu=new Gui::MenuItem();snapMenu->setCommand("Snaps");*snapMenu << "Osnap E" << "Osnap M" << "Osnap P" << "Ortho";*openMatrixMenu << snapMenu;

    const std::size_t groupCount =
        lamynus_menu_group_count();

    for (
        std::size_t groupIndex = 0;
        groupIndex < groupCount;
        ++groupIndex
    )
    {
        const char* title =
            lamynus_menu_group_title(groupIndex);

        if (!title) {
            continue;
        }

        auto* submenu =
            new Gui::MenuItem();

        submenu->setCommand(title);
        if(std::string(title)=="File")*submenu << "Import3dm" << "Export3dm" << "Copy3dm" << "Paste3dm" << "ExportLayerSelection3dm" << "ExportSession3dm" << "CopySession3dm";
        if(std::string(title)=="Curve")*submenu << "PointsOn";
        if(std::string(title)=="Transform")*submenu << "LAMYNUS_ReleaseFromCage";

        const std::size_t commandCount =
            lamynus_menu_group_command_count(
                groupIndex
            );

        for (
            std::size_t commandIndex = 0;
            commandIndex < commandCount;
            ++commandIndex
        )
        {
            const char* command =
                lamynus_menu_group_command_id(
                    groupIndex,
                    commandIndex
                );

            if (command) {
                *submenu << command;
            }
        }

        *openMatrixMenu << submenu;
    }

    return root;
}


Gui::ToolBarItem* Workbench::setupToolBars() const
{
    // Exchange is visible without opening the sidebar's File group.
    auto* root=Gui::StdWorkbench::setupToolBars();
    auto* exchange=new Gui::ToolBarItem(root);
    exchange->setCommand("3DM");
    *exchange << "Import3dm" << "Export3dm" << "Copy3dm" << "Paste3dm" << "ExportLayerSelection3dm" << "ExportSession3dm" << "CopySession3dm";
    return root;
}


Gui::ToolBarItem*
Workbench::setupCommandBars() const
{
    return
        Gui::StdWorkbench::setupCommandBars();
}
