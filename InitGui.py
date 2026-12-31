# SPDX-License-Identifier: LGPL-2.1-or-later

import os
import sys
import FreeCADGui as Gui


class LamynusWorkbench(Gui.Workbench):
    MenuText = "Lamynus"
    ToolTip = "Lamynus Jewelry CAD"

    def Initialize(self):
        import Part  # Native Surface History derives from the Part document feature.
        # Khi user chọn Lamynus thì load native GUI module.
        import LamynusGui
        from ThreeDmArchiveState import ensure_preview_observer
        ensure_preview_observer()

    def GetClassName(self):
        # Link Python shell tới native Workbench.
        return "LamynusGui::Workbench"

    def Activated(self):
        from ThreeDmClipboard import install_shortcuts
        install_shortcuts()

    def Deactivated(self):
        from ThreeDmClipboard import remove_shortcuts
        remove_shortcuts()


# FreeCAD's loader may own __file__; resolve the actual workbench source.
_lamynus_root = os.path.dirname(LamynusWorkbench.Initialize.__code__.co_filename)
os.environ['LAMYNUS_PLUGIN_ROOT'] = _lamynus_root
_lamynus_bin = os.path.join(_lamynus_root, 'bin')
if os.path.isdir(_lamynus_bin):
    sys.path.insert(0, _lamynus_bin)
LamynusWorkbench.Icon = os.path.join(
    _lamynus_root,
    "Resources", "branding", "Lamynus-Gold-Icon.png",
)
Gui.addWorkbench(LamynusWorkbench())
