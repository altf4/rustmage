pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Each,
                    kinds: CREATURE_KIND | ENCHANTMENT_KIND,
                },
                BattlefieldGroupEffect::Destroy,
            ),
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    ),
    ..CardRules::EMPTY
};
