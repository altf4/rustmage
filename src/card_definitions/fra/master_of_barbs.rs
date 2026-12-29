// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::AnyNoncombatSources,
            combat_only: false,
            opponent_only: true,
            one_or_more: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::grow_group(
            BattlefieldGroup::YOUR_CREATURES,
            1,
            0,
        )],
    }],
    ..CardRules::EMPTY
};
