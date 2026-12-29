// Complete Oracle/XMage: live controlled Zombie lord and exact acquired graveyard embalm.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::CreatureGroupBonus {
        filters: &[CreatureFilter::YOURS.with_subtype("Zombie")],
        stats: Stats {
            power: 1,
            toughness: 1,
        },
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::GrantEmbalmTargets],
    )],
    ..CardRules::EMPTY
};
