"""MS-OVBA class module entity helper shared by Word and PowerPoint add-in builders."""

from ms_ovba.Models.Entities.module_base import ModuleBase


class ClassModule(ModuleBase):
    """MS-OVBA procedural class module (MODULETYPE=0x0022, PROJECT entry Class=<name>)."""

    def __init__(self, name: str) -> None:
        super().__init__(name)
        # ModuleBase.pack() emits MODULETYPE 0x0022 (class/document) when type == "Document".
        self.type = "Document"

    def to_project_module_string(self) -> str:
        return f"Class={self.modName.value}"
