const CREATURE: TargetSpec = TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND));
const AURA: TargetSpec = TargetSpec::one(TargetRule::Filtered {
    base: &TargetRule::in_your_graveyard(ENCHANTMENT_KIND),
    predicate: &TargetPredicate::Subtype("Aura"),
});
const RETURN: Instruction = Instruction::return_targets(ReturnSpec::OWNER);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return a creature",
            targets: TargetPlan::Single(CREATURE),
            program: &[RETURN],
        },
        SpellMode {
            text: "Return an Aura",
            targets: TargetPlan::Single(AURA),
            program: &[RETURN],
        },
        SpellMode {
            text: "Return a creature, then an Aura",
            targets: TargetPlan::Groups(&[CREATURE, AURA]),
            program: &[RETURN, Instruction::SelectGroup(1), RETURN],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
