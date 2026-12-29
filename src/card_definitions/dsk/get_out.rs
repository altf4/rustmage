// Typed behavior from the complete pinned Oracle and XMage sources.
const OWN_CREATURE_OR_ENCHANTMENT: TargetRule = TargetRule::Filtered {
    base: &object(1 | 32),
    predicate: &TargetPredicate::OwnedByController,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target creature or enchantment spell.",
            targets: one(TargetRule::spell(1 | 32)),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Return one or two target creatures and/or enchantments you own to your hand.",
            targets: TargetPlan::Single(TargetSpec {
                rule: OWN_CREATURE_OR_ENCHANTMENT,
                min: 1,
                max: 2,
            }),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
