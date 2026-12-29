const OWN: TargetRule = TargetRule::your_permanent(1 | 16);
const GRAVEYARD: TargetRule = TargetRule::Object(ObjectTarget {
    kinds: 1 | 16,
    max_mana: 3,
    ..ObjectTarget::YOUR_GRAVEYARD
});
const BLINK: Instruction = Instruction::BlinkImmediately {
    counter: None,
    tapped: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Blink a controlled artifact or creature",
            targets: one(OWN),
            program: &[BLINK],
        },
        SpellMode {
            text: "Return an artifact or creature from your graveyard",
            targets: one(GRAVEYARD),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[TargetSpec::one(OWN), TargetSpec::one(GRAVEYARD)]),
            program: &[
                BLINK,
                Instruction::SelectGroup(1),
                Instruction::return_targets(ReturnSpec::OWNER),
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
