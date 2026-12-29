// Complete Oracle and pinned TestOfIdentity.java reviewed. The second mode
// discards if possible and draws only after an actual discard event.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "I Am Klingon — target Klingon gets +1/+1 and double strike",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Subtype("Klingon"),
            }),
            program: &[
                Instruction::grow(Subject::Targets, 1, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::DOUBLE_STRIKE,
                },
            ],
        },
        SpellMode::untargeted(
            "I Am Starfleet — discard a card; if you do, draw two",
            &[
                Instruction::Discard {
                    players: PlayerSet::Controller,
                    amount: DiscardAmount::Cards(AmountValue::Fixed(1)),
                    remember: Some(DiscardResult::Count),
                },
                Instruction::IfAmountAtLeast {
                    value: AmountValue::MovedCount,
                    minimum: 1,
                    skip: 1,
                },
                Instruction::draw(2),
            ],
        ),
    ]),
    ..CardRules::EMPTY
};
