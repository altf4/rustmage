const PAIR: MeldPair = MeldPair {
    source: Card::from_catalogue_id(6824),
    partner: Card::from_catalogue_id(6840),
    combined: Card::from_catalogue_id(6826),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackDeclared {
            minimum: 1,
            power_min: None,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LoseLifeScaled(
                PlayerSet::Opponent,
                AmountValue::Stat(StatValue::AllAttackingCreatures),
            ),
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::AllAttackingCreatures),
            ),
            Instruction::MeldIfOwned(PAIR, MeldCondition::AttackingPair),
        ],
    }],
    ..CardRules::EMPTY
};
