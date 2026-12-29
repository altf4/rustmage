pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Somersault — {0} — Target creature gets +2/+2 until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, 2, 2)],
        },
        SpellMode {
            text: "Meteor Strikes — {2} — Double target creature's power and toughness until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::double_stats(Subject::Targets)],
        },
        SpellMode {
            text: "Final Heaven — {6}{G} — Triple target creature's power and toughness until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::MultiplyStats {
                subject: Subject::Targets,
                factor: 3,
            }],
        },
    ]),
    mode_costs: Some(&[
        ManaCost::ZERO,
        generic(2),
        ManaCost::with_symbols(6, &[ChoiceColor::Green]),
    ]),
    ..CardRules::EMPTY
};
