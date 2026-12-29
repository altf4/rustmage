// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
                    tap: true,
                    ..ActivationCost::mana(generic(3))
                },
                &[Instruction::put_group_counters(
                    BattlefieldGroup::YOUR_CREATURES,
                    CounterKind::PlusOne,
                    1,
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
