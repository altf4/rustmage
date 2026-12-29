// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target artifact.",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Glorious Decay deals 4 damage to target creature with flying.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::damage(4)],
        },
        SpellMode {
            text: "Exile target card from a graveyard. Draw a card.",
            targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[Instruction::EXILE, Instruction::draw(1)],
        },
    ]),
    ..CardRules::EMPTY
};
