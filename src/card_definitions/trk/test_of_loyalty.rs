// Oracle and pinned XMage reviewed. The modes have distinct graveyard ownership rules.
const ANY_GRAVE_CARD: TargetRule = TargetRule::graveyard(0, TargetRelation::Any);
const OWN_GRAVE_CREATURE: TargetRule = TargetRule::in_your_graveyard(CREATURE_KIND);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Plain, Simple Garak — exile a graveyard card and draw",
            targets: one(ANY_GRAVE_CARD),
            program: &[Instruction::EXILE, Instruction::draw(1)],
        },
        SpellMode {
            text: "Of the Obsidian Order — return your creature card to hand",
            targets: one(OWN_GRAVE_CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ]),
    ..CardRules::EMPTY
};
