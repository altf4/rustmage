// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::SPELL),
            TargetSpec::one(TargetRule::LAND),
        ]),
        &[
            Instruction::Counter,
            Instruction::draw(1),
            Instruction::mill(PlayerSet::Controller, 3),
            Instruction::SelectGroup(1),
            Instruction::Untap(Subject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
