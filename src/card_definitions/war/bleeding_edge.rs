// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, -2, -2),
            Instruction::ensure_army(Card::from_catalogue_id(11159)),
            Instruction::amass(&["Zombie"], 2),
        ],
    ),
    ..CardRules::EMPTY
};
