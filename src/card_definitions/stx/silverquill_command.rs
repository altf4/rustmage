const CREATURE: TargetSpec = TargetSpec::one(TargetRule::Creature);
const GRAVEYARD: TargetSpec = TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: 2,
});
const PLAYER: TargetSpec = TargetSpec::one(TargetRule::Player {
    opponent_only: false,
});
const OPPONENT: TargetSpec = TargetSpec::one(TargetRule::Player {
    opponent_only: true,
});
const GROW: Instruction = Instruction::Grow {
    subject: Subject::Targets,
    power: 3,
    toughness: 3,
};
const FLY: Instruction = Instruction::GrantKeywords {
    subject: Subject::Targets,
    keywords: Keywords::FLYING,
};
const DRAW: Instruction = Instruction::Draw(PlayerSet::Targeted, 1);
const LOSE: Instruction = Instruction::LoseLife(PlayerSet::Targeted, 1);
const SACRIFICE: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::Sacrifice,
    players: PlayerSet::Targeted,
    filter: SacrificeFilter::CREATURE,
    amount: 1,
    optional_skip: None,
};
const SECOND: Instruction = Instruction::SelectGroup(1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Grant flight and reanimate",
            targets: TargetPlan::Groups(&[CREATURE, GRAVEYARD]),
            program: &[
                GROW,
                FLY,
                SECOND,
                Instruction::ReturnTargets(ReturnSpec::OWNER),
            ],
        },
        SpellMode {
            text: "Grant flight and draw",
            targets: TargetPlan::Groups(&[CREATURE, PLAYER]),
            program: &[GROW, FLY, SECOND, DRAW, LOSE],
        },
        SpellMode {
            text: "Grant flight and demand a sacrifice",
            targets: TargetPlan::Groups(&[CREATURE, OPPONENT]),
            program: &[GROW, FLY, SECOND, SACRIFICE],
        },
        SpellMode {
            text: "Reanimate and draw",
            targets: TargetPlan::Groups(&[GRAVEYARD, PLAYER]),
            program: &[
                Instruction::ReturnTargets(ReturnSpec::OWNER),
                SECOND,
                DRAW,
                LOSE,
            ],
        },
        SpellMode {
            text: "Reanimate and demand a sacrifice",
            targets: TargetPlan::Groups(&[GRAVEYARD, OPPONENT]),
            program: &[
                Instruction::ReturnTargets(ReturnSpec::OWNER),
                SECOND,
                SACRIFICE,
            ],
        },
        SpellMode {
            text: "Draw and demand a sacrifice",
            targets: TargetPlan::Groups(&[PLAYER, OPPONENT]),
            program: &[DRAW, LOSE, SECOND, SACRIFICE],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};
