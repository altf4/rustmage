const WOLF: KeywordGrant = KeywordGrant::matching(
    CreatureFilter {
        subtype: Some("Wolf"),
        ..CreatureFilter::OTHER_YOURS
    },
    Keywords::TRAMPLE,
);
const WEREWOLF: KeywordGrant = KeywordGrant::matching(
    CreatureFilter {
        subtype: Some("Werewolf"),
        ..CreatureFilter::OTHER_YOURS
    },
    Keywords::TRAMPLE,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 3,
            colored: [0, 0, 0, 0, 1, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
        cycling: false,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(WOLF),
            StaticAbilityFragment::KeywordGrant(WEREWOLF),
        ],
    }],
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
