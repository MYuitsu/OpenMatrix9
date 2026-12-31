// Native API compatibility for the official FreeCAD 1.1.4 host only.
#pragma once
#include <FCConfig.h>
// Lamynus uses UTF-8 string literals throughout its Qt adapter. This is a source
// conversion option, not a Qt binary ABI change.
#undef QT_NO_CAST_FROM_ASCII
#include "WindowsDistanceMacros.h"
#include <fastsignals/signal.h>
#include <App/Application.h>
#include <App/Document.h>
#include <Gui/Control.h>
#include <QFileInfo>
#include <string>
#include <Standard_Handle.hxx>
namespace occ { template<class T> using handle=opencascade::handle<T>; }

inline int lamynusGlobalTransaction() {
    int id=0;App::GetApplication().getActiveTransaction(&id);return id;
}
inline int lamynusBookedTransaction(const App::Document& doc) {
    if(doc.hasPendingTransaction())return doc.getTransactionID(true);
    return App::GetApplication().getActiveDocument()==&doc?lamynusGlobalTransaction():0;
}
inline int lamynusOpenTransaction(App::Document& doc,const std::string& name) {
    doc.openTransaction(name.c_str());
    const int id=lamynusGlobalTransaction();
    if(id==0)return 0;
    return id;
}
inline bool lamynusClosingTransaction(const App::Document& doc) {
    // FreeCAD 1.1 clears the global ID before emitting its before-close signal.
    // Scope the older host's callback to its active modeling document.
    return doc.hasPendingTransaction() && App::GetApplication().getActiveDocument()==&doc;
}
inline void lamynusCommitTransaction(App::Document& doc) {
    if(doc.hasPendingTransaction())doc.commitTransaction();
    else if(App::GetApplication().getActiveDocument()==&doc)App::GetApplication().closeActiveTransaction(false,lamynusGlobalTransaction());
}
inline void lamynusAbortTransaction(App::Document& doc) {
    if(doc.hasPendingTransaction())doc.abortTransaction();
    else if(App::GetApplication().getActiveDocument()==&doc)App::GetApplication().closeActiveTransaction(true,lamynusGlobalTransaction());
}
inline bool lamynusReadOnlyFile(const App::Document& doc) {
    const QFileInfo file(QString::fromUtf8(doc.FileName.getValue()));
    return file.exists()&&!file.isWritable();
}
inline bool lamynusAlterDocument(const App::Document*) {return Gui::Control().isAllowedAlterDocument();}
inline bool lamynusAlterView(const App::Document*) {return Gui::Control().isAllowedAlterView();}
inline bool lamynusAlterSelection(const App::Document*) {return Gui::Control().isAllowedAlterSelection();}
