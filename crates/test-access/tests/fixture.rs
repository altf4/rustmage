mod legality;

use rustmage_test_access::fixture;

mod hidden {
    use super::fixture;

    #[fixture]
    struct Wrapper<T>(T);

    #[fixture]
    impl<T> Wrapper<T>
    where
        T: Copy,
    {
        #[inline]
        pub(self) fn read(&self) -> T {
            macro_rules! value {
                () => {
                    self.0
                };
            }
            value!()
        }

        fn map<U>(&self, f: impl FnOnce(T) -> U) -> U {
            f(self.read())
        }
    }

    #[fixture]
    impl<T> AsRef<T> for Wrapper<T> {
        fn as_ref(&self) -> &T {
            &self.0
        }
    }

    #[fixture]
    impl Wrapper<u8> {
        const VALUE: u8 = 7;
        fn make() -> Self {
            Self(Self::VALUE)
        }
    }

    #[fixture]
    fn double(value: u8) -> u8 {
        fn add(a: u8, b: u8) -> u8 {
            a + b
        }
        add(value, value)
    }

    #[fixture]
    std::thread_local! {
        static COUNT: u8 = const { Wrapper::VALUE };
    }
}

#[test]
fn exposes_signatures_and_preserves_bodies_and_trait_impls() {
    let value = hidden::Wrapper::make();
    assert_eq!(value.read(), hidden::Wrapper::VALUE);
    assert_eq!(*value.as_ref(), value.0);
    assert_eq!(value.map(hidden::double), 14);
    hidden::COUNT.with(|count| assert_eq!(*count, value.0));
}
