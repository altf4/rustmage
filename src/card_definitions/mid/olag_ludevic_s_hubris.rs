pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        as_transform: Some(AsTransformEffect::CopyLinkedCreatureWithFaceName {
            exceptions: CopyExceptions {
                base: Some((4, 4)),
                add_colors: colors::BLUE | colors::BLACK,
                add_zombie_subtype: true,
                ..CopyExceptions::NONE
            },
            legendary: true,
            counter: CounterKind::PlusOne,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
