const ZOMBIES: KeywordGrant = KeywordGrant::matching(
    CreatureFilter::OTHER_YOURS.with_subtype("Zombie"),
    Keywords::VIGILANCE,
);
const WARD: TriggeredAbility = TriggeredAbility::ward::<2>();

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(ZOMBIES)],
    }],
    triggers: &[
        WARD,
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                legendary: true,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            &[Instruction::CopyCreatureFromDeathEvent(&CopyExceptions {
                base: Some((2, 2)),
                add_colors: colors::BLACK,
                add_zombie_subtype: true,
                remove_legendary: true,
                ..CopyExceptions::NONE
            })],
        ),
    ],
    ..CardRules::EMPTY
};
