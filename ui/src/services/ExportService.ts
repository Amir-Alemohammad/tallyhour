import { COMMANDS } from "../constants/commands";
import type { ExportApi } from "../types/api";
import type { ExportPreview } from "../types/generated/ExportPreview";
import type { ExportRequest } from "../types/generated/ExportRequest";
import type { ExportSaved } from "../types/generated/ExportSaved";
import { TauriBridge } from "./TauriBridge";

export class ExportService implements ExportApi {
  preview(request: ExportRequest): Promise<ExportPreview> {
    return TauriBridge.invoke(COMMANDS.exportPreview, { request });
  }
  save(request: ExportRequest): Promise<ExportSaved | null> {
    return TauriBridge.invoke(COMMANDS.exportFile, { request });
  }
}
