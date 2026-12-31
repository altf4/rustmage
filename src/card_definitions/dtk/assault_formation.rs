pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledCombatDamageByToughness],
    }],
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::GREEN),
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::DEFENDER),
            }),
            &[Instruction::TargetsAttackWithoutDefenderThisTurn],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[],
                effect: BattlefieldGroupEffect::Modify {
                    power: 0,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::NONE,
                },
            }],
        ),
    ],
    ..CardRules::EMPTY
};
