pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::IfOtherLandsAtLeast(2),
    activated: &[
        ActivatedAbility::TAP_RED,
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red])),
            &[
                Instruction::ChangeForm {
                    subject: Subject::Source,
                    mode: AnimationTypeMode::AddCreature,
                    spec: &AnimationSpec {
                        creature_types: AnimationCreatureTypes::Additional(&["Goblin"]),
                        base: Some((3, 2)),
                        ..AnimationSpec::UNTIL_END_OF_TURN
                    },
                    colors: Some(colors::RED),
                    base_size: None,
                },
                Instruction::GrantSourceTriggerUntilEndOfTurn(0),
            ],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
        &[Instruction::CreateTokensAttacking {
            token: Card::from_catalogue_id(5324),
            amount: AmountValue::Fixed(1),
            tapped: true,
        }],
    )],
    ..CardRules::EMPTY
};
