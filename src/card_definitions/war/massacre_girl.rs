// Direct typed behavior from the pinned Oracle and XMage sources.
const SWEEP: Instruction = Instruction::grow_group(BattlefieldGroup::OTHER_CREATURES, -1, -1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility::enters(&[
            SWEEP,
            Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::AnyCreatureDeath,
                ability: 1,
                once: false,
            },
        ]),
        TriggeredAbility::untargeted(TriggerCondition::Reflexive, &[SWEEP]),
    ],
    ..CardRules::EMPTY
};
