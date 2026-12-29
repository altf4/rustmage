// Pinned Oracle and complete XMage class: either optional graveyard exile and life,
// or one Clue and life loss.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Exile up to one target card from a graveyard. You gain 2 life.",
                targets: TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Any)),
                program: &[Instruction::Exile, Instruction::gain_life(2)],
            },
            SpellMode {
                text: "Investigate. You lose 2 life.",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::create_tokens(Card(5296), 1),
                    Instruction::lose_life(2),
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
