pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::OTHER_YOURS.with_subtype("Elemental")],
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Red, ChoiceColor::Green],
        )),
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Elemental"),
                ..CountFilter::controlled(0)
            })),
            power: 1,
            toughness: 1,
        }],
    )],
    ..CardRules::EMPTY
};
