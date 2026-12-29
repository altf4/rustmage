// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::CreateRole {
                token: Card(5248),
                subject: Subject::Targets,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::Threshold {
                    value: StepValue::EnchantedCreatures,
                    minimum: Some(1),
                    maximum: None,
                },
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::Draw,
                    relation: CastRelation::You,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::lose_life(1), Instruction::draw(1)],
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
