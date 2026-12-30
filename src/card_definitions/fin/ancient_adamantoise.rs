const REDIRECT: ReplacementSpec = ReplacementSpec::RedirectControlledDamageToSource;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 20),
    keywords: Keywords::VIGILANCE,
    triggers: &[
        TriggeredAbility::ward::<3>(),
        TriggeredAbility::dies(&[
            Instruction::ExileGraveyardArrival {
                from: TriggerObject::Source,
                result: ArrivalExile::Only,
            },
            Instruction::create_tapped_tokens(Card(5302), 10),
        ]),
    ],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::RetainDamageDuringCleanup],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, REDIRECT)],
        },
    ],
    ..CardRules::EMPTY
};
