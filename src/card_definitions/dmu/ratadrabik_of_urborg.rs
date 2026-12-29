const ZOMBIES: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    source_only: false,
    own_turn: false,
    filter: CreatureFilter {
        subtype: Some("Zombie"),
        ..CreatureFilter::OTHER_YOURS
    },
    keywords: Keywords::VIGILANCE,
};
const WARD: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::Ward,
    targets: TargetPlan::NONE,
    program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
};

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
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                legendary: true,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::CopyCreatureFromDeathEvent(&CopyExceptions {
                base: Some((2, 2)),
                add_colors: 1 << ChoiceColor::Black as usize,
                add_zombie_subtype: true,
                remove_legendary: true,
                ..CopyExceptions::NONE
            })],
        },
    ],
    ..CardRules::EMPTY
};
