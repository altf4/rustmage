// Activation permission is not a haste keyword grant or attack permission.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::ActivateControlledCreaturesAsHaste],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: GROUPS,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::any_color(2),
            quality: &ManaQuality::restricted(ManaRestriction::CreatureActivation),
        },
    )])],
    ..CardRules::EMPTY
};
