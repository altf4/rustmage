pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::ControlledTotalCreaturePower, 8),
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                3,
                &[ChoiceColor::Red, ChoiceColor::Red],
            )),
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[],
                effect: BattlefieldGroupEffect::Grant(Keywords::MENACE),
            }],
        )
    }],
    ..CardRules::EMPTY
};
