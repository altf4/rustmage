// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(1))],
        },
        TriggeredAbility {
            condition: TriggerCondition::CardDrawn {
                relation: CastRelation::Opponent,
                ordinal: None,
            },
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::LoseLife(
                PlayerSet::DrawingPlayer,
                AmountValue::Fixed(1),
            )],
        },
    ],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    ..CardRules::EMPTY
};
