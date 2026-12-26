(fn_item) @function.around
(fn_item body: (block "{" (_)* @function.inside "}"))
(test_item) @function.around
[(struct_item) (enum_item) (trait_item) (impl_item) (service_item) (layer_item) (bundle_item)] @class.around
(struct_item (field) @class.inside)
(enum_item (variant) @class.inside)
(line_comment)+ @comment.around
(doc_comment)+ @comment.around
