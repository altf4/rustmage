pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::BecomeDayNight(DayNight::Night),
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
            Instruction::GrantTargetTriggerUntilEndOfTurn(0),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Red, ChoiceColor::Green],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
