pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green; 2]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::RequireAllBlockersForTargets { group: 0 }],
        )
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MustBeBlockedByAll],
    }],
    ..CardRules::EMPTY
};
