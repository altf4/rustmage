// Direct Oracle and pinned XMage behavior; gated pending interaction validation.
const DAMAGE_TARGET: TargetPlan = one(TargetRule::CREATURE_OR_PLANESWALKER);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        // Each entry is exactly one of the three possible pairs, in printed order.
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Deal 4 damage to target creature or planeswalker; create a Cadet.",
                targets: DAMAGE_TARGET,
                program: &[
                    Instruction::damage(4),
                    Instruction::create_tokens(Card(5298), 1),
                ],
            },
            SpellMode {
                text: "Deal 4 damage to target creature or planeswalker; draw a card.",
                targets: DAMAGE_TARGET,
                program: &[Instruction::damage(4), Instruction::draw(1)],
            },
            SpellMode {
                text: "Create a Cadet; draw a card.",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::create_tokens(Card(5298), 1),
                    Instruction::draw(1),
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
