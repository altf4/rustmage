pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::IfOtherLandsAtLeast(2),
    activated: &[
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
            &[
                Instruction::ChangeForm {
                    subject: Subject::Source,
                    mode: AnimationTypeMode::AddCreature,
                    spec: &AnimationSpec {
                        creature_types: AnimationCreatureTypes::Additional(&["Beholder"]),
                        base: Some((3, 3)),
                        keywords: Keywords::MENACE,
                        ..AnimationSpec::UNTIL_END_OF_TURN
                    },
                    colors: Some(colors::BLACK),
                    base_size: None,
                },
                Instruction::GrantSourceTriggerUntilEndOfTurn(0),
            ],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfAttacksDefendingPlayer),
        targets: one(TargetRule::graveyard(0, TargetRelation::DefendingPlayer)),
        program: &[Instruction::EXILE],
    }],
    ..CardRules::EMPTY
};
