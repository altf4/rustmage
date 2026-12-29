pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::GrantTrigger {
                stats: Stats {
                    power: 2,
                    toughness: 2,
                },
                keywords: Keywords::NONE,
                ability: 0,
            },
        )],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(
            &TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
        ),
        targets: one(TargetRule::permanent(
            16 | 32,
            TargetRelation::DefendingPlayer,
        )),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
