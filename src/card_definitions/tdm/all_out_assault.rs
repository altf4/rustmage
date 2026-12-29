const GRANT: KeywordGrant = KeywordGrant::matching(CreatureFilter::YOURS, Keywords::DEATHTOUCH);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::KeywordGrant(GRANT),
        StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::YOURS],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        },
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::YourMainPhase,
                event: &TriggerCondition::SelfEnters,
            },
            &[
                Instruction::CombatAndMainAfterCurrentMain(1),
                Instruction::ScheduleTurnTrigger {
                    event: TurnCallbackEvent::Attack,
                    ability: 1,
                    once: true,
                },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedTargetEvent,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
