// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card(5238), 1),
            Instruction::may_sacrifice(SacrificeFilter::ARTIFACT, 1),
            Instruction::Reflexive { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_group(
            &[BattlefieldFilter::CREATURE],
            AmountValue::Fixed(2),
        )],
    }],
    ..CardRules::EMPTY
};
