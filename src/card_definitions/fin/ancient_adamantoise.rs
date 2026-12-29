const REDIRECT: ReplacementSpec = ReplacementSpec::RedirectControlledDamageToSource;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 20),
    keywords: Keywords::VIGILANCE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::CounterUnlessPayCosts {
                subject: CounterSubject::Related,
                costs: &[ResolutionCost {
                    mana: generic(3),
                    ..ResolutionCost::FREE
                }],
                exile: false,
            }],
        ),
        TriggeredAbility::dies(&[
            Instruction::ExileDepartedSource,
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
