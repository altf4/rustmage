pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(
                BattlefieldGroup::OTHER_ATTACKERS,
                1,
                0,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::PreventNextTargetCombatDamageToPlayersForTokens(Card(6677))],
        },
    ],
    ..CardRules::EMPTY
};
