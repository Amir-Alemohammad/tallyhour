export type PickerItem<V> = {
  value: V;
  label: string;
  short?: string;
  color?: string;
  meta?: string;
  muted?: boolean;
  separator?: boolean;
};

export type PickerRow<V> = PickerItem<V> & { showSeparator: boolean };
