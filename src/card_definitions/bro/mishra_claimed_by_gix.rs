const PAIR: MeldPair = MeldPair {
    source: Card::from_catalogue_id(6824),
    partner: Card::from_catalogue_id(6840),
    combined: Card::from_catalogue_id(6826),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YouAttack,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::Stat(StatValue::AllAttackingCreatures),
            ),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::AllAttackingCreatures),
            ),
            Instruction::MeldIfOwned(PAIR, MeldCondition::AttackingPair),
        ],
    }],
    ..CardRules::EMPTY
};
