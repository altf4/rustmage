pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::OTHER_YOURS.with_subtype("Soldier")],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White; 2]))
            },
            &[Instruction::put_group_counters(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    subtype: Some("Soldier"),
                    ..BattlefieldFilter::YOURS
                }]),
                CounterKind::PlusOne,
                1,
            )],
        )
    }],
    ..CardRules::EMPTY
};
