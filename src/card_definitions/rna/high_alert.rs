pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::ControlledCombatDamageByToughness,
            StaticAbilityFragment::ControlledAttackWithoutDefender,
        ],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::White, ChoiceColor::Blue],
        )),
        one(TargetRule::CREATURE),
        &[Instruction::Untap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
