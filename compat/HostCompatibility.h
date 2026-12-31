// Keep the adapter on the supported API of each matching FreeCAD SDK.
#pragma once
#if defined(LAMYNUS_STOCK_FREECAD)
#include "freecad11/StockCompatibility.h"
#else
#include <App/Application.h>
#include <App/Document.h>
#include <Gui/Control.h>
#include <string>
inline int lamynusGlobalTransaction() {
    return App::GetApplication().getGlobalTransaction();
}
inline int lamynusBookedTransaction(const App::Document& doc) {
    return doc.getBookedTransactionID();
}
inline bool lamynusClosingTransaction(const App::Document& doc) {
    return doc.transacting();
}
inline int lamynusOpenTransaction(App::Document& doc, const std::string& name) {
    return doc.openTransaction(name);
}
inline void lamynusCommitTransaction(App::Document& doc) { doc.commitTransaction(); }
inline void lamynusAbortTransaction(App::Document& doc) { doc.abortTransaction(); }
inline bool lamynusAlterDocument(App::Document* doc) {
    return Gui::Control().isAllowedAlterDocument(doc);
}
inline bool lamynusReadOnlyFile(const App::Document& doc) {
    return doc.isReadOnlyFile();
}
inline bool lamynusAlterView(App::Document* doc) {
    return Gui::Control().isAllowedAlterView(doc);
}
inline bool lamynusAlterSelection(App::Document* doc) {
    return Gui::Control().isAllowedAlterSelection(doc);
}
#endif
