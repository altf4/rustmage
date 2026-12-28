pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5477), 1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::OpponentSpellTaxDuringOwnTurn(1),
            StaticAbilityFragment::OpponentNonmanaActivationTaxDuringOwnTurn(1),
        ],
    }],
    ..CardRules::EMPTY
};
