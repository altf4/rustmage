pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::IfOtherLandsAtLeast(2),
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::GREEN),
            &[
                Instruction::ActivationXWithMinimum {
                    symbols: 1,
                    minimum: 1,
                },
                Instruction::ChangeForm {
                    subject: Subject::Source,
                    mode: AnimationTypeMode::AddCreature,
                    spec: &AnimationSpec {
                        creature_types: AnimationCreatureTypes::Additional(&["Hydra"]),
                        ..AnimationSpec::UNTIL_END_OF_TURN
                    },
                    colors: Some(colors::GREEN),
                    base_size: Some(AmountValue::ChosenX),
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
