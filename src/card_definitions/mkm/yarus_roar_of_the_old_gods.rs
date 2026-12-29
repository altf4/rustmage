const HASTE: KeywordGrant = KeywordGrant::matching(CreatureFilter::OTHER_YOURS, Keywords::HASTE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(HASTE)],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerDamaged {
                subject: DamageSubject::ControlledFaceDownCreatures,
                combat_only: true,
                opponent_only: false,
                one_or_more: true,
            },
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                face_down: true,
                ..DepartureRule::YOUR_CREATURE_DIES
            }),
            &[
                Instruction::CaptureEntryResult,
                Instruction::ReturnDepartedPermanentFaceDown,
                Instruction::TurnEntryResultFaceUp,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
