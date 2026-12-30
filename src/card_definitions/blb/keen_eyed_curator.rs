// Direct typed behavior from pinned Oracle and XMage sources.
const CONDITION: StatValue = StatValue::AtLeast {
    value: &StatValue::LinkedExileCardTypes,
    minimum: 4,
};
const MODIFIER: ScalingModifier = ScalingModifier::source(CONDITION, 4, 4);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::TRAMPLE).when(CONDITION),
            ),
            StaticAbilityFragment::ScalingModifier(MODIFIER),
        ],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(1)),
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::EXILE_LINKED],
    )],
    ..CardRules::EMPTY
};
