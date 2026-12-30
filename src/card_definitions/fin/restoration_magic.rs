pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Cure — {0} — Target permanent gains hexproof and indestructible until end of turn.",
            targets: one(TargetRule::PERMANENT),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            }],
        },
        SpellMode {
            text: "Cura — {1} — Target permanent gains hexproof and indestructible until end of turn. You gain 3 life.",
            targets: one(TargetRule::PERMANENT),
            program: &[
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                },
                Instruction::gain_life(3),
            ],
        },
        SpellMode::untargeted(
            "Curaga — {3}{W} — Permanents you control gain hexproof and indestructible until end of turn. You gain 6 life.",
            &[
                Instruction::GrantPermanentsThisTurn(
                    Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                ),
                Instruction::gain_life(6),
            ],
        ),
    ]),
    mode_costs: Some(&[
        ManaCost::ZERO,
        generic(1),
        ManaCost::with_symbols(3, &[ChoiceColor::White]),
    ]),
    ..CardRules::EMPTY
};
