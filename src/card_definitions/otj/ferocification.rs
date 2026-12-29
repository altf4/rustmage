// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Target creature you control gets +2/+0 until end of turn.",
                targets: one(TargetRule::YOUR_CREATURE),
                program: &[Instruction::grow(Subject::Targets, 2, 0)],
            },
            SpellMode {
                text: "Target creature you control gains menace and haste until end of turn.",
                targets: one(TargetRule::YOUR_CREATURE),
                program: &[Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::HASTE.union(Keywords::MENACE),
                }],
            },
        ])],
    }],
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
