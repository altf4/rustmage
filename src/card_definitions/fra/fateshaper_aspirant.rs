// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Return target legendary card from your graveyard to your hand.",
                targets: one(TargetRule::Filtered {
                    base: &TargetRule::in_your_graveyard(0),
                    predicate: &TargetPredicate::Legendary,
                }),
                program: &[Instruction::RETURN_TO_HAND],
            },
            SpellMode {
                text: "Put a +1/+1 counter on target creature. It gains vigilance and indestructible until end of turn.",
                targets: one(TargetRule::CREATURE),
                program: &[
                    Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                    Instruction::GrantKeywords {
                        subject: Subject::Targets,
                        keywords: Keywords::VIGILANCE.union(Keywords::INDESTRUCTIBLE),
                    },
                ],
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
