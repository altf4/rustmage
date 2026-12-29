const WOLF: KeywordGrant = KeywordGrant::matching(
    CreatureFilter::OTHER_YOURS.with_subtype("Wolf"),
    Keywords::TRAMPLE,
);
const WEREWOLF: KeywordGrant = KeywordGrant::matching(
    CreatureFilter::OTHER_YOURS.with_subtype("Werewolf"),
    Keywords::TRAMPLE,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
        one(TargetRule::CREATURE),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    )],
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
