pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Untap target permanent you control. Target player draws two cards.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::your_permanent(0)),
                TargetSpec::one(TargetRule::PLAYER),
            ]),
            program: &[
                Instruction::Untap(Subject::Targets),
                Instruction::SelectGroup(1),
                Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(2)),
            ],
        },
        SpellMode {
            text: "Create an Officer and draw two cards.",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::create_tokens(Card::from_catalogue_id(6008), 1),
                Instruction::draw(2),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
