import { DATA_TEXT } from "../constants/data";

/** The import dialog texts that carry a value. */
export class DataCopy {
  static orderSample(date: string): string {
    return `${DATA_TEXT.orderSampleBefore}${date}${DATA_TEXT.orderSampleAfter}`;
  }

  static more(count: number): string {
    return `${DATA_TEXT.moreBefore}${count}${DATA_TEXT.moreAfter}`;
  }
}
