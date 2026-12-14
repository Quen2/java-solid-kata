export interface MultiFunctionDevice {
  print(content: string): string;
  scan(content: string): string;
  fax(content: string): string;
}
