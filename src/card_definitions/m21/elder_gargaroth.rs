const MODES: &[SpellMode] = &[
    SpellMode {
        text: "Create a Beast",
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card(5271),
            amount: 1,
            tapped: false,
        }],
    },
    SpellMode {
        text: "Gain three life",
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    },
    SpellMode {
        text: "Draw one card",
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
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
