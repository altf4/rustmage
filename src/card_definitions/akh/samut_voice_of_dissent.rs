// Direct typed rules from the pinned Oracle and XMage sources.
const GRANT: KeywordGrant = KeywordGrant::matching(CreatureFilter::OTHER_YOURS, Keywords::HASTE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLASH
        .union(Keywords::DOUBLE_STRIKE)
        .union(Keywords::VIGILANCE)
        .union(Keywords::HASTE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(GRANT)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::OTHER_CREATURE),
        program: &[Instruction::Untap(Subject::Targets)],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
