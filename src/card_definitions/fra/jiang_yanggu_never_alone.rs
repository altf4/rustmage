// Authored from pinned Oracle and complete XMage sources; awaiting rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5436), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_PERMANENTS,
                predicates: &[TargetPredicate::Token],
                effect: BattlefieldGroupEffect::UNTAP,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
