// Eggs qualify both when the combat ability triggers and when it resolves.
const OTHER_DINOSAURS: KeywordGrant = KeywordGrant::matching(
    CreatureFilter::OTHER_YOURS.with_subtype("Dinosaur"),
    Keywords::HASTE,
);

const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::KeywordGrant(OTHER_DINOSAURS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    static_groups: GROUPS,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card::from_catalogue_id(5571), 2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Egg"),
                        ..CountFilter::controlled(0)
                    }),
                    1,
                ),
                event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            },
            &[
                Instruction::sacrifice(
                    PlayerSet::Controller,
                    SacrificeFilter {
                        subtype: Some("Egg"),
                        ..SacrificeFilter::ANY
                    },
                    1,
                ),
                Instruction::create_tokens(Card::from_catalogue_id(5327), 1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
