pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(8687),
        1,
    )])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::ZERO),
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::ActivationXWithMinimum {
                    symbols: 1,
                    minimum: 0,
                },
                Instruction::SetResolvedBaseStats {
                    subject: Subject::Targets,
                    power: Some(ResolvedStatValue::ChosenX),
                    toughness: Some(ResolvedStatValue::ChosenX),
                },
                Instruction::ChangeCreatureTypesUntilEndTurn {
                    subject: Subject::Targets,
                    types: &["Giant"],
                    additional: true,
                },
            ],
        )
    }],

    ..CardRules::EMPTY
};
