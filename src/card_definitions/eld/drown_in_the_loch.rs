const LIMIT: &TargetPredicate = &TargetPredicate::ManaValueAtMostControllerGraveyardCards;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target spell with mana value at most the number of cards in its controller's graveyard.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Spell,
                predicate: LIMIT,
            }),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Destroy target creature with mana value at most the number of cards in its controller's graveyard.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: LIMIT,
            }),
            program: &[Instruction::Destroy],
        },
    ]),
    ..CardRules::EMPTY
};
