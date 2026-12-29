pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::BLUE }>(),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(5))
            },
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_PERMANENTS,
                predicates: &[TargetPredicate::Subtype("Soldier")],
                effect: BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::NONE,
                },
            }],
        ),
    ],
    entry: EntryTapped::UnlessRevealOrControlSubtype("Soldier"),
    ..CardRules::EMPTY
};
