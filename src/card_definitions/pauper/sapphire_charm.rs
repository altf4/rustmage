pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target player draws a card at the beginning of the next turn's upkeep.",
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::ScheduleStepForTargetPlayer {
                step: TriggerStep::Upkeep,
                ability: 0,
            }],
        },
        SpellMode {
            text: "Target creature gains flying until end of turn.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            }],
        },
        SpellMode {
            text: "Target creature an opponent controls phases out. (While it's phased out, it's treated as though it doesn't exist. It phases in before its controller untaps during their next untap step.)",
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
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
