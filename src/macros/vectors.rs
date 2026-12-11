macro_rules! vector_impl {
    ($({
        Dimension: $vec_dim: expr,
        Consts: {
            $($const_name: ident = $const_value: expr);* $(;)?
        }
        Methods: {
            $(
                $method_name: ident($($method_params: tt)*) $(-> $ret_ty: ty)? $method_impl: block
            )*
        }
        ConstMethods: {
            $(
                const $const_method_name: ident($($const_method_params: tt)*) $(-> $const_ret_ty: ty)? $const_method_impl: block
            )*
        }
    })*) => {
        $(impl<N> $crate::vectors::Vector<N, $vec_dim>
        where
            N: $crate::number::Number
        {
            $(pub const $const_name: Self = $const_value;)*

            $(
            pub fn $method_name($($method_params)*) $(-> $ret_ty)? $method_impl
            )*

            $(
            pub const fn $const_method_name($($const_method_params)*) $(-> $const_ret_ty)? $const_method_impl
            )*
        })*
    };
}
