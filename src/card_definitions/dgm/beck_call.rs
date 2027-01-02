pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::AnyCreatureEntry,
                ability: 0,
                once: false,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5237), 4),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::may(1), Instruction::draw(1)],
    )],
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(19971),
            Card::from_catalogue_id(19972),
        ]),
        fuse: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
