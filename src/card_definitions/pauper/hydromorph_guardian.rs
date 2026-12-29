pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue]))
        },
        one(TargetRule::SpellTargetsPermanent {
            controller: CastRelation::You,
            kinds: CREATURE_KIND,
        }),
        &[Instruction::Counter],
    )],
    ..CardRules::EMPTY
};
