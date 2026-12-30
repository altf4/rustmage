// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::create_tokens(Card(5489), 1),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Ninja"),
                        ..CountFilter::controlled(0)
                    }),
                    5,
                ),
                skip: 1,
            },
            Instruction::LoseLifeFraction {
                players: PlayerSet::DamagedPlayer,
                fraction: LifeFraction::HalfRoundedUp,
            },
        ],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                subtype: Some("Ninja"),
                attacking: true,
                ..CreatureFilter::YOURS
            },
            Keywords::DEATHTOUCH,
        ))],
    }],
    extras: &CardExtras {
        sneak_costs: &[ManaCost::with_symbols(
            0,
            &[ChoiceColor::White, ChoiceColor::Black],
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
