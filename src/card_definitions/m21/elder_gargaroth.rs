const MODES: &[SpellMode] = &[
    SpellMode::untargeted(
        "Create a Beast",
        &[Instruction::create_tokens(Card(5271), 1)],
    ),
    SpellMode::untargeted("Gain three life", &[Instruction::gain_life(3)]),
    SpellMode::untargeted("Draw one card", &[Instruction::draw(1)]),
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::REACH
        .union(Keywords::VIGILANCE)
        .union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksOrBlocks,
        &[Instruction::modal(MODES)],
    )],
    ..CardRules::EMPTY
};
