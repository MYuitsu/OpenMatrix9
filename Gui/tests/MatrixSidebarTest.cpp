#include <QtTest/QtTest>
#include <QMainWindow>
#include <QToolButton>
#include <QAction>
#include <QLabel>
#include <QComboBox>
#include <QFrame>
#include <QSettings>
#include <QMenu>
#include "MatrixSidebar.h"
#include "RustBridge.h"
using namespace LamynusGui;
class MatrixSidebarTest : public QObject {
    Q_OBJECT
private slots:
    void workspaceControlsDispatchAndRefreshAvailability() {
        QMainWindow window; bool available=false;std::size_t executed=std::size_t(-1);
        MatrixSidebar sidebar(&window,QStringLiteral(LAMYNUS_RESOURCE_DIR),
            {[&](std::size_t){return available;},[&](std::size_t command){executed=command;return true;}});
        auto* select=sidebar.findChild<QToolButton*>("LamynusWorkspaceSelectAll");QVERIFY(select);
        QVERIFY(!select->isEnabled());select->click();QCOMPARE(executed,std::size_t(-1));
        auto* views=sidebar.findChild<QToolButton*>("LamynusWorkspaceViews");QVERIFY(views);QVERIFY(views->menu());
        QCOMPARE(views->menu()->actions().size(),7);
        available=true;sidebar.refreshAvailability();QVERIFY(select->isEnabled());select->click();
        QCOMPARE(QString::fromUtf8(lamynus_command_icon(executed)),QString("SelectAll"));
        auto* top=sidebar.findChild<QAction*>("LamynusWorkspaceViewTop");QVERIFY(top);QVERIFY(top->isEnabled());top->trigger();
        QCOMPARE(QString::fromUtf8(lamynus_command_icon(executed)),QString("ViewTop"));
        available=false;sidebar.refreshAvailability();QVERIFY(!top->isEnabled());QVERIFY(!views->isEnabled());
    }
    void referencePanelsHaveCompactRowsAndControls() {
        QMainWindow window;MatrixSidebar sidebar(&window,QStringLiteral(LAMYNUS_RESOURCE_DIR),{});
        QCOMPARE(sidebar.findChildren<QWidget*>(QRegularExpression("LamynusSelectorRow[0-2]")).size(),3);
        QCOMPARE(sidebar.findChildren<QToolButton*>(QRegularExpression("LamynusInfoIcon\\d+")).size(),22);
        QCOMPARE(sidebar.findChildren<QToolButton*>(QRegularExpression("LamynusLayerCurrent\\d+")).size(),32);
        QCOMPARE(sidebar.findChildren<QToolButton*>(QRegularExpression("LamynusLayerLock\\d+")).size(),32);
        QCOMPARE(sidebar.findChildren<QComboBox*>(QRegularExpression("LamynusDisplayCombo\\d")).size(),2);
        QCOMPARE(sidebar.findChildren<QFrame*>("LamynusProjectCategory").size(),5);
        auto* label=sidebar.findChild<QToolButton*>("LamynusGroup10");QVERIFY(label);QCOMPARE(label->text(),QString("SubD"));
        auto* info=sidebar.findChild<QToolButton*>("LamynusInfoIcon0");QVERIFY(info);QVERIFY(!info->isEnabled());
        auto* lock=sidebar.findChild<QToolButton*>("LamynusLayerLock0");QVERIFY(lock);QVERIFY(!lock->isEnabled());
        window.setCentralWidget(new QWidget(&window));window.resize(1000,700);window.show();sidebar.activate();
        QTest::qWait(40);
        auto* firstDisplay=sidebar.findChild<QToolButton*>("LamynusDisplayToggle0");
        auto* lastDisplay=sidebar.findChild<QToolButton*>("LamynusDisplay4");
        QCOMPARE(lastDisplay->y(),firstDisplay->y());
        for(int r=0;r<2;++r){auto* first=sidebar.findChild<QToolButton*>(QString("LamynusInfoIcon%1").arg(r*11));
            auto* last=sidebar.findChild<QToolButton*>(QString("LamynusInfoIcon%1").arg(r*11+10));QCOMPARE(last->y(),first->y());}
        auto* extra=sidebar.findChild<QToolButton*>("LamynusSnapExtra0");
        QCOMPARE(sidebar.findChild<QToolButton*>("LamynusGridSnap")->y(),extra->y());
    }
    void disabledIconsStayColoredAndCannotExecute() {
        lamynus_sidebar_reset(); QMainWindow window; int executions=0;
        MatrixSidebar sidebar(&window, QStringLiteral(LAMYNUS_RESOURCE_DIR),
            {[](std::size_t){return false;}, [&executions](std::size_t){++executions;return true;}});
        auto* button=sidebar.findChild<QToolButton*>("LamynusCommand2");
        QVERIFY(button); QVERIFY(!button->isEnabled());
        QCOMPARE(button->icon().pixmap(24,24,QIcon::Disabled).toImage(),
                 button->icon().pixmap(24,24,QIcon::Normal).toImage());
        auto before=lamynus_sidebar_history_count();button->click();
        QCOMPARE(executions,0);QCOMPARE(lamynus_sidebar_history_count(),before);
        auto* snap=sidebar.findChild<QToolButton*>("LamynusSnapEnd");QVERIFY(snap);
        QCOMPARE(snap->icon().pixmap(24,24,QIcon::Disabled).toImage(),snap->icon().pixmap(24,24,QIcon::Normal).toImage());
    }
    void displayButtonsUseInstalledModeIcons() {
        QMainWindow window;
        MatrixSidebar sidebar(&window, QStringLiteral(LAMYNUS_RESOURCE_DIR), {});
        auto* button=sidebar.findChild<QToolButton*>("LamynusDisplay0");
        QVERIFY(button);
        QVERIFY(!button->isEnabled());
        QSettings assets(QStringLiteral(LAMYNUS_RESOURCE_DIR "/menu/icons.ini"),QSettings::IniFormat);
        QImage source(QStringLiteral(LAMYNUS_RESOURCE_DIR "/")+assets.value("Dial_Wireframe/image").toString());
        QVERIFY(!source.isNull());
        QCOMPARE(button->icon().pixmap(button->iconSize()).toImage().convertToFormat(QImage::Format_ARGB32),
                 source.scaled(button->iconSize(),Qt::KeepAspectRatio,Qt::SmoothTransformation).convertToFormat(QImage::Format_ARGB32));
    }
    void snapButtonsUseSelectedInstalledAssets() {
        QMainWindow window;
        MatrixSidebar sidebar(&window, QStringLiteral(LAMYNUS_RESOURCE_DIR), {});
        auto* button=sidebar.findChild<QToolButton*>("LamynusSnapEnd");
        QVERIFY(button);
        QVERIFY(!button->isEnabled());
        QSettings assets(QStringLiteral(LAMYNUS_RESOURCE_DIR "/menu/icons.ini"),QSettings::IniFormat);
        QImage source(QStringLiteral(LAMYNUS_RESOURCE_DIR "/")+assets.value("ToolsObjectSnapEnd/image").toString());
        QVERIFY(!source.isNull());
        QCOMPARE(button->icon().pixmap(button->iconSize()).toImage().convertToFormat(QImage::Format_ARGB32),
                 source.scaled(button->iconSize(),Qt::KeepAspectRatio,Qt::SmoothTransformation).convertToFormat(QImage::Format_ARGB32));
    }
    void closedMainMenuCanBeRestored() {
        lamynus_sidebar_reset();QMainWindow window;
        MatrixSidebar sidebar(&window, QStringLiteral(LAMYNUS_RESOURCE_DIR), {});
        sidebar.findChild<QToolButton*>("LamynusSectionClose1")->click();
        QCOMPARE(lamynus_sidebar_section_flags(1),0u);
        auto* restore=sidebar.findChild<QAction*>("LamynusRestorePanels");QVERIFY(restore);
        restore->trigger();QCOMPARE(lamynus_sidebar_section_flags(1),1u);
    }
    void externalExecutionRefreshesHistory() {
        QMainWindow window;
        MatrixSidebar sidebar(&window, QStringLiteral(LAMYNUS_RESOURCE_DIR), {[](std::size_t){return true;}, [](std::size_t){return true;}});
        auto before=lamynus_sidebar_history_count();
        lamynus_sidebar_record_execution(0,true);
        sidebar.refreshAvailability();
        QCOMPARE(sidebar.findChildren<QToolButton*>(QRegularExpression("LamynusHistory\\d+")).size(),int(std::min(before+1,std::size_t(20))));
    }
    void layoutSelectionAndReset() {
        lamynus_sidebar_reset(); QMainWindow window;
        MatrixSidebar sidebar(&window, QStringLiteral(LAMYNUS_RESOURCE_DIR), {[](std::size_t){return false;}, [](std::size_t){return false;}});
        QCOMPARE(sidebar.findChildren<QAbstractButton*>(QRegularExpression("LamynusSectionTitle\\d")).size(),7);
        QCOMPARE(sidebar.findChildren<QToolButton*>(QRegularExpression("LamynusGroup\\d+")).size(),18);
        QCOMPARE(sidebar.findChildren<QToolButton*>(QRegularExpression("LamynusQuick\\d+")).size(),11);
        auto* group=sidebar.findChild<QToolButton*>("LamynusGroup7"); QVERIFY(group); group->click();
        QCOMPARE(lamynus_sidebar_selected_group(),std::size_t(7));
        lamynus_sidebar_set_section(0,false,true); sidebar.refreshState();
        sidebar.findChild<QToolButton*>("LamynusGroup5")->click();
        QCOMPARE(lamynus_sidebar_section_flags(0),1u);
        for(auto* button:sidebar.findChildren<QToolButton*>(QRegularExpression("LamynusCommand\\d+"))) QVERIFY(!button->isEnabled());
    }
    void successFailureAndDockRestoration() {
        lamynus_sidebar_reset(); QMainWindow window;
        QDockWidget other("Tree",&window); window.addDockWidget(Qt::LeftDockWidgetArea,&other);
        bool success=false;
        MatrixSidebar sidebar(&window, QStringLiteral(LAMYNUS_RESOURCE_DIR), {[](std::size_t){return true;}, [&success](std::size_t){return success;}});
        window.resize(1000,800); window.show(); other.show();
        sidebar.activate(); QVERIFY(!other.isVisible());
        auto count=sidebar.findChildren<QWidget*>().size();
        for(int i=0;i<3;++i) {sidebar.deactivate(); QVERIFY(other.isVisible()); sidebar.activate();}
        QCOMPARE(sidebar.findChildren<QWidget*>().size(),count);
        auto* button=sidebar.findChild<QToolButton*>("LamynusCommand0"); QVERIFY(button);
        auto before=lamynus_sidebar_history_count(); button->click(); QCOMPARE(lamynus_sidebar_history_count(),before);
        success=true; button->click(); QCOMPARE(lamynus_sidebar_history_count(),std::min(before+1,std::size_t(20)));
        success=false; before=lamynus_sidebar_history_count(); button->click(); QCOMPARE(lamynus_sidebar_history_count(),before);
        sidebar.deactivate(); QVERIFY(other.isVisible());
    }
};
QTEST_MAIN(MatrixSidebarTest)
#include "MatrixSidebarTest.moc"
