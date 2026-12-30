// Typed behavior from the complete pinned Oracle and XMage sources.
const OWN_CREATURE_OR_ENCHANTMENT: TargetRule = TargetRule::Filtered {
    base: &object(CREATURE_KIND | ENCHANTMENT_KIND),
    predicate: &TargetPredicate::OwnedByController,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target creature or enchantment spell.",
            targets: one(TargetRule::spell(CREATURE_KIND | ENCHANTMENT_KIND)),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Return one or two target creatures and/or enchantments you own to your hand.",
            targets: TargetPlan::between(1, 2, OWN_CREATURE_OR_ENCHANTMENT),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
