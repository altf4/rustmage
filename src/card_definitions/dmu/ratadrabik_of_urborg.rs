const ZOMBIES: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    source_only: false,
    own_turn: false,
    filter: CreatureFilter {
        relation: 0,
        other: true,
        subtype: Some("Zombie"),
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    keywords: Keywords::VIGILANCE,
};
const WARD: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::Ward,
    targets: TargetPlan::NONE,
    program: &[Instruction::CounterUnlessPay {
        cost: ManaCost {
            colored: [0; 6],
            generic: 2,
        },
        subject: CounterSubject::Related,
        exile: false,
        unpaid_skip: 0,
    }],
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(0, ZOMBIES)],
    }],
    extras: &CardExtras {
        keyword_grants: &[ZOMBIES],
        ..CardExtras::EMPTY
    },
    triggers: &[
        WARD,
        TriggeredAbility {
            condition: TriggerCondition::OtherControlledLegendaryCreatureDies,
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
