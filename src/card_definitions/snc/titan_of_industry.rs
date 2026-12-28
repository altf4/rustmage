const ARTIFACT_OR_ENCHANTMENT: TargetSpec = TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 16 | 32,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
});
const PLAYER: TargetSpec = TargetSpec::one(TargetRule::Player {
    opponent_only: false,
});
const GAIN: Instruction = Instruction::GainLife(PlayerSet::Targeted, AmountValue::Fixed(5));
const RHINO: Instruction = Instruction::create_tokens(Card(7239), 1);
const SHIELD: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::CounterDistribution {
        kind: CounterKind::Shield,
        filter: BattlefieldFilter {
            kinds: 1,
            relation: 0,
            nonland: false,
            tapped: None,
            without: Keywords::NONE,
            subtype: None,
            max_mana: u32::MAX,
        },
    },
    players: PlayerSet::Controller,
    filter: SacrificeFilter::ANY,
    amount: AmountValue::Fixed(1),
    optional_skip: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Destroy an artifact or enchantment; target player gains 5 life",
                targets: TargetPlan::Groups(&[ARTIFACT_OR_ENCHANTMENT, PLAYER]),
                program: &[Instruction::Destroy, Instruction::SelectGroup(1), GAIN],
            },
            SpellMode {
                text: "Destroy an artifact or enchantment; create a Rhino Warrior",
                targets: TargetPlan::Single(ARTIFACT_OR_ENCHANTMENT),
                program: &[Instruction::Destroy, RHINO],
            },
            SpellMode {
                text: "Destroy an artifact or enchantment; put a shield counter on a creature",
                targets: TargetPlan::Single(ARTIFACT_OR_ENCHANTMENT),
                program: &[Instruction::Destroy, SHIELD],
            },
            SpellMode {
                text: "Target player gains 5 life; create a Rhino Warrior",
                targets: TargetPlan::Single(PLAYER),
                program: &[GAIN, RHINO],
            },
            SpellMode {
                text: "Target player gains 5 life; put a shield counter on a creature",
                targets: TargetPlan::Single(PLAYER),
                program: &[GAIN, SHIELD],
            },
            SpellMode {
                text: "Create a Rhino Warrior; put a shield counter on a creature",
                targets: TargetPlan::NONE,
                program: &[RHINO, SHIELD],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
