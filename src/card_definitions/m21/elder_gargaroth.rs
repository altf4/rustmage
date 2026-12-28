const MODES: &[SpellMode] = &[
    SpellMode {
        text: "Create a Beast",
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5271), 1)],
    },
    SpellMode {
        text: "Gain three life",
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(3)],
    },
    SpellMode {
        text: "Draw one card",
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::REACH
        .union(Keywords::VIGILANCE)
        .union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksOrBlocks,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(MODES)],
    }],
    ..CardRules::EMPTY
};
