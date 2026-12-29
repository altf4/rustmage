// Complete Oracle/XMage: live controlled Zombie lord and exact acquired graveyard embalm.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::CreatureGroupBonus {
        filters: &[CreatureFilter {
            subtype: Some("Zombie"),
            ..CreatureFilter::YOURS
        }],
        stats: Stats {
            power: 1,
            toughness: 1,
        },
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        program: &[Instruction::GrantEmbalmTargets],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
