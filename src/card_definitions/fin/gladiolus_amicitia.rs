// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Land,
                1,
                true,
            ))],
        },
        TriggeredAbility {
            condition: TriggerCondition::LandEntersYou,
            targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
            program: &[
                Instruction::grow(Subject::Targets, 2, 2),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
            ],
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
