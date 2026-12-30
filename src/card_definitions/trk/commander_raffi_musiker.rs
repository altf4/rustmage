// Pinned Oracle and complete XMage class: either optional graveyard exile and life,
// or investigate and lose life.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Exile up to one target card from a graveyard. You gain 2 life.",
            targets: TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[Instruction::EXILE, Instruction::gain_life(2)],
        },
        SpellMode::untargeted(
            "Investigate. You lose 2 life.",
            &[
                Instruction::investigate(Card(5296), 1),
                Instruction::lose_life(2),
            ],
        ),
    ])])],
    ..CardRules::EMPTY
};
