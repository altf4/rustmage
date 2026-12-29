// Full Oracle/XMage reviewed: the targeted ability is distinct from the mana ability.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Red]))
                .with_self_sacrifice(),
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            &[Instruction::damage(6)],
        ),
    ],
    ..CardRules::EMPTY
};
