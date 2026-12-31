#include "CoreNotes.h"
#include "Workbench.h"
#include "GumballGeometry.h"
#include "GumballController.h"
#include "GumballFrameObjects.h"
#include "GumballAssociativeScale.h"
#include "HistoryFeature.h"
#include "EditSpecialTypes.h"
#include "SurfaceHistory.h"
#include "BuilderHistory.h"
#include "CageFeature.h"
#include "CoreUnits.h"
#include "CoreObjects.h"
#include "CoreRebuild.h"
#include "CurveParameterPoint.h"
#include "CoreGeometryContract.h"
#include "CoreCPlanes.h"

#include <Base/Console.h>
#include <Base/Interpreter.h>
#include <Base/PyObjectBase.h>
#include <Base/Tools.h>

#include <Gui/Application.h>


void CreateLamynusCommands();
void AddThreeDmMethods(PyObject*);
void AddLayerDocumentMethods(PyObject*);
void AddModelingSnapMethods(PyObject*);
void AddSnapQueryMethods(PyObject*);
void AddModelingCurveMethods(PyObject*);
void AddThreeDmRegistryMethods(PyObject*);


namespace LamynusGui
{

class Module final :
    public Py::ExtensionModule<Module>
{
public:

    Module()
        : Py::ExtensionModule<Module>(
            "LamynusGui"
        )
    {
        initialize(
            "Lamynus GUI module"
        );
    }
};


PyObject* initModule()
{
    return
        Base::Interpreter().addModule(
            new Module
        );
}

} // namespace LamynusGui


PyMOD_INIT_FUNC(LamynusGui)
{
    if (!Gui::Application::Instance)
    {
        PyErr_SetString(
            PyExc_ImportError,
            "LamynusGui cannot be loaded "
            "without FreeCAD GUI."
        );

        PyMOD_Return(nullptr);
    }

    PyObject* module =
        LamynusGui::initModule();
    // Register the Part-derived document type only after its base module has
    // initialized. FreeCAD restores LamynusGui::SurfaceHistory by importing
    // this module even when the workbench has not been selected in this session.
    PyObject* part = PyImport_ImportModule("Part");
    if (!part)
    {
        PyMOD_Return(nullptr);
    }
    Py_DECREF(part);
    LamynusGui::GumballScaleCompound::init();
    LamynusGui::SurfaceHistory::init();
    LamynusGui::CoreNotes::registerTypes();
    AddThreeDmMethods(module);
    AddLayerDocumentMethods(module);
    AddModelingSnapMethods(module);
    AddSnapQueryMethods(module);
    AddModelingCurveMethods(module);
    AddThreeDmRegistryMethods(module);
    LamynusGui::initializeHistoryTypes();
    LamynusGui::initializeCurveParameterTypes();
    LamynusGui::addCurveParameterMethods(module);
    LamynusGui::initializeUnitTypes();
    LamynusGui::addUnitMethods(module);
    LamynusGui::addObjectSnapshotMethods(module);
    LamynusGui::addGumballGeometryMethods(module);
    LamynusGui::initializeGumballFrameTypes();
    LamynusGui::addGumballFrameObjectMethods(module);
    LamynusGui::GumballController::instance().addMethods(module);
    LamynusGui::CoreRebuild::addDeliveryTestMethods(module);
    LamynusGui::addGeometryContractMethods(module);
    LamynusGui::addCPlaneMethods(module);
    LamynusGui::initializeEditSpecialTypes();
    LamynusGui::initializeBuilderHistoryTypes();
    AddBuilderHistoryMethods(module);
    LamynusGui::initializeCageTypes();
    LamynusGui::AddCageMethods(module);

    Base::Console().message(
        "Loading Lamynus GUI...\n"
    );

    // Register native FreeCAD workbench.
    LamynusGui::Workbench::init();

    // Commands are described by Rust.
    CreateLamynusCommands();

    Base::Console().message(
        "Lamynus GUI loaded.\n"
    );

    PyMOD_Return(module);
}
