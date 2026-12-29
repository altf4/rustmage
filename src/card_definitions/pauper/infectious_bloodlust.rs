pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::AttachedToSource,
            ..DepartureRule::CREATURE_DIES
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(1),
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Name("Infectious Bloodlust"),
                1,
            )),
        ],
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::attachment_stats(2, 1),
                StaticAbilityFragment::AttachmentKeywords(Keywords::HASTE),
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttachedCreatureAttacksEachCombat],
        },
    ],

    ..CardRules::EMPTY
};
