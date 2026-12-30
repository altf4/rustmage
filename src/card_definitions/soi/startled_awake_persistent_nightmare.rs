pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::mill(PlayerSet::Targeted, 13)],
    ),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2])),
            &[Instruction::ReturnGraveyardSourceTransformed],
        )
    }],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
