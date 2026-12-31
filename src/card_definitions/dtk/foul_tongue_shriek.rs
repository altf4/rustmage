const ATTACKERS: AmountValue = AmountValue::Stat(StatValue::AttackingCreatures);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::LoseLife(PlayerSet::Targeted, ATTACKERS),
            Instruction::GainLife(PlayerSet::Controller, ATTACKERS),
        ],
    ),

    ..CardRules::EMPTY
};
