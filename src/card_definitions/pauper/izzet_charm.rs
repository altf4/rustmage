pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target noncreature spell unless its controller pays {2}.",
            targets: one(TargetRule::Spell {
                controller: CastRelation::Any,
                kinds: 0,
                excluded: CREATURE_KIND,
            }),
            program: &[Instruction::counter_unless_pay::<2>(
                CounterSubject::Targets,
            )],
        },
        SpellMode {
            text: "Izzet Charm deals 2 damage to target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(2)],
        },
        SpellMode::untargeted(
            "Draw two cards, then discard two cards.",
            &[Instruction::draw(2), Instruction::discard(2)],
        ),
    ]),
    ..CardRules::EMPTY
};
