// Direct typed behavior from complete pinned Oracle and XMage sources.
const CREATURES: BattlefieldFilter = BattlefieldFilter::CREATURE;
const GROUP: &[BattlefieldFilter] = &[
    CREATURES,
    BattlefieldFilter {
        kinds: 0,
        subtype: Some("Vehicle"),
        ..CREATURES
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::Matching(GROUP),
                BattlefieldGroupEffect::RemoveKeywords(Keywords::INDESTRUCTIBLE),
            ),
            Instruction::affect_group(
                BattlefieldGroup::Matching(GROUP),
                BattlefieldGroupEffect::Destroy,
            ),
        ],
    ),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: true,
        origin: ActivationOrigin::Hand,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
