pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target player draws a card at the beginning of the next turn's upkeep.",
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::ScheduleStepForTargetPlayer {
                step: TriggerStep::Upkeep,
                ability: 0,
            }],
        },
        SpellMode {
            text: "Target creature gains flying until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            }],
        },
        SpellMode {
            text: "Target creature an opponent controls phases out. (While it's phased out, it's treated as though it doesn't exist. It phases in before its controller untaps during their next untap step.)",
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::PhaseOut(Subject::Targets)],
        },
    ]),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(
            PlayerSet::EventPlayer,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
