pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
                colors: colors::BLUE | colors::RED,
                minimum: 7,
            }],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::RevealFirstOwnTurnDraw {
                land: 0,
                nonland: 1,
            }],
        },
    ],
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::RevealedFirstDraw, &[Instruction::draw(1)]),
        TriggeredAbility {
            condition: TriggerCondition::RevealedFirstDraw,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(3)],
        },
    ],
    ..CardRules::EMPTY
};
