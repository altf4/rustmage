// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                required_kinds: ARTIFACT_KIND,
                ..CreatureFilter::YOURS
            }]),
            BattlefieldGroupEffect::GrantAbilities(Keywords::MENACE),
        )],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
