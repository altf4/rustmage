// Pinned XMage: mode two checks the live controlled counter-bearing permanent at resolution.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Put a +1/+1 counter on target creature. It gains vigilance until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::VIGILANCE,
                },
            ],
        },
        SpellMode::untargeted(
            "Draw a card if you control a permanent with a counter on it.",
            &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::CounterBearingPermanents),
                    minimum: 1,
                    skip: 1,
                },
                Instruction::draw(1),
            ],
        ),
    ])])],
    ..CardRules::EMPTY
};
