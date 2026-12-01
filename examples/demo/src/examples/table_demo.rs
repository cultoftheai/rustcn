use gpui::{FontWeight, IntoElement, prelude::*, px};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

const INVOICES: [(&str, &str, &str, &str); 7] = [
    ("INV001", "Paid", "Credit Card", "$250.00"),
    ("INV002", "Pending", "PayPal", "$150.00"),
    ("INV003", "Unpaid", "Bank Transfer", "$350.00"),
    ("INV004", "Paid", "Credit Card", "$450.00"),
    ("INV005", "Paid", "PayPal", "$550.00"),
    ("INV006", "Pending", "Bank Transfer", "$200.00"),
    ("INV007", "Unpaid", "Credit Card", "$300.00"),
];

pub fn table_demo() -> impl IntoElement {
    markup! {
        <Table caption="A list of your recent invoices.">
            <TableHeader>
                <TableRow>
                    <TableHead w={px(100.)}>"Invoice"</TableHead>
                    <TableHead>"Status"</TableHead>
                    <TableHead>"Method"</TableHead>
                    <TableHead justify_end>"Amount"</TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                for (ix, (invoice, status, method, amount)) in INVOICES.into_iter().enumerate() {
                    <TableRow id={("invoice", ix)}>
                        <TableCell w={px(100.)} font_weight={FontWeight::MEDIUM}>{invoice}</TableCell>
                        <TableCell>{status}</TableCell>
                        <TableCell>{method}</TableCell>
                        <TableCell justify_end>{amount}</TableCell>
                    </TableRow>
                }
            </TableBody>
            <TableFooter>
                <TableRow>
                    <TableCell col_span={3}>"Total"</TableCell>
                    <TableCell justify_end>"$2,500.00"</TableCell>
                </TableRow>
            </TableFooter>
        </Table>
    }
}
