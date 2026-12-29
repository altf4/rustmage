pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Create two 1/1 red Goblin creature tokens.",
            &[Instruction::create_tokens(Card(5324), 2)],
        ),
        SpellMode {
            text: "Target creature gets +X/+X until end of turn, where X is the number of creatures you control.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
                power: 1,
                toughness: 1,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
