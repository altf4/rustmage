// Complete typed Oracle behavior; see paired source provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "You may sacrifice a permanent. If you do, draw two cards.",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_sacrifice(SacrificeFilter::ANY, 1),
                Instruction::draw(2),
            ],
        },
        SpellMode {
            text: "You gain 5 life.",
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(5)],
        },
        SpellMode {
            text: "Destroy target nonland permanent with mana value 2 or less.",
            targets: one(TargetRule::Object(ObjectTarget {
                nonland: true,
                max_mana: 2,
                ..ObjectTarget::ANY
            })),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
