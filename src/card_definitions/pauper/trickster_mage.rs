pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana_and_tap(ManaCost::BLUE)
        },
        one(object(CREATURE_KIND | LAND_KIND | ARTIFACT_KIND)),
        &[Instruction::may(1), Instruction::TapOrUntap],
    )],
    ..CardRules::EMPTY
};
