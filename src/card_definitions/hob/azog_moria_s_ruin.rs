pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE),
        program: &[
            Instruction::Destroy,
            Instruction::EnsureArmy {
                player: PlayerSet::TargetController,
                token: Card::GoblinArmyToken,
            },
            Instruction::Amass {
                player: PlayerSet::TargetController,
                amount: AmountValue::TargetCreaturePower,
                subtype: &["Goblin"],
                remember: false,
            },
            Instruction::DrawIfTargetController,
        ],
    }],
    ..CardRules::EMPTY
};
