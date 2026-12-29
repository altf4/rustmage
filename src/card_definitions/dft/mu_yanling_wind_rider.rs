// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter::YOURS.with_subtype("Vehicle"),
            Keywords::FLYING,
        ))],
    }],
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card(5470), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Creatures {
                    filter: CreatureFilter {
                        keyword: Keywords::FLYING,
                        ..CreatureFilter::YOURS
                    },
                    qualification: DamageQualification::Any,
                },
                combat_only: true,
                opponent_only: false,
                one_or_more: true,
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
