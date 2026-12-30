// Oracle and pinned XMage reviewed. The graveyard mode can target either graveyard.
const GRAVE_CARD: TargetRule = TargetRule::graveyard(0, TargetRelation::Any);
const SMALL_ARTIFACT_OR_ENCHANTMENT: TargetRule = TargetRule::Object(ObjectTarget {
    kinds: ARTIFACT_KIND | ENCHANTMENT_KIND,
    max_mana: 3,
    ..ObjectTarget::ANY
});
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Alter the Past — exile a graveyard card and gain two life",
            targets: one(GRAVE_CARD),
            program: &[Instruction::EXILE, Instruction::gain_life(2)],
        },
        SpellMode {
            text: "Obliterate the Transwarp Network — destroy a small artifact or enchantment",
            targets: one(SMALL_ARTIFACT_OR_ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
