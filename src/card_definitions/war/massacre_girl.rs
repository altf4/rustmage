// Direct typed behavior from the pinned Oracle and XMage sources.
const SWEEP: Instruction = Instruction::grow_group(
    BattlefieldGroup::Creatures(&[CreatureFilter {
        other: true,
        ..CreatureFilter::ANY
    }]),
    -1,
    -1,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                SWEEP,
                Instruction::ScheduleTurnTrigger {
                    event: TurnCallbackEvent::AnyCreatureDeath,
                    ability: 1,
                    once: false,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[SWEEP],
        },
    ],
    ..CardRules::EMPTY
};
