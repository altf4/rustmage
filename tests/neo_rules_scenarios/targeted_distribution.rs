use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CREATURE: BattlefieldFilter = BattlefieldFilter {
    kinds: 1,
    relation: 0,
    nonland: false,
    tapped: None,
    without: Keywords::NONE,
    subtype: None,
    max_mana: u32::MAX,
};
const DISTRIBUTE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Permanent,
            }),
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
        ]),
        &[
            Instruction::ReturnTargets(ReturnSpec::OWNER),
            Instruction::SelectGroup(1),
            Instruction::DistributeCountersAmongTargetPlayersPermanents {
                total: 4,
                kind: CounterKind::PlusOne,
                filters: &[
                    CREATURE,
                    BattlefieldFilter {
                        kinds: 0,
                        subtype: Some("Vehicle"),
                        ..CREATURE
                    },
                ],
            },
        ],
    ),
    ..CardRules::EMPTY
};
fn begin(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn assign(g: &Game, id: CardId) -> Action {
    Action::ChooseEffectObject {
        object: g.object_ref(id),
    }
}

#[test]
fn independently_targeted_player_defines_nontargeted_counter_recipients() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &DISTRIBUTE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let opposing = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.state.objects[opposing as usize].gained_keywords = Keywords::HEXPROOF;
    let vehicle = put(&mut g, p.other(), "Mobile Homestead", Zone::Battlefield);
    let wrong = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let mut self_target = g.clone();
    announce(
        &mut self_target,
        spell,
        &[Target::Card(own), Target::Player(p)],
    );
    begin(&mut self_target);
    assert!(self_target.on_battlefield(own));
    let returned = assign(&self_target, own);
    for _ in 0..4 {
        act(&mut self_target, returned.clone());
    }
    assert_eq!(self_target.counter_count(own, CounterKind::PlusOne), 4);
    announce(
        &mut g,
        spell,
        &[Target::Card(own), Target::Player(p.other())],
    );
    let mut lost_player = g.clone();
    lost_player.state.players[p.other().index()].hexproof_until_end_turn = true;
    settle(&mut lost_player);
    assert!(lost_player.on_battlefield(own));
    assert_eq!(lost_player.counter_count(own, CounterKind::PlusOne), 0);
    let mut lost_card = g.clone();
    lost_card.move_object(own, Zone::Exile);
    begin(&mut lost_card);
    let protected = assign(&lost_card, opposing);
    assert!(lost_card.legal_actions().contains(&protected));
    act(&mut lost_card, Action::ChooseOptional { accept: false });
    assert_eq!(lost_card.counter_count(opposing, CounterKind::PlusOne), 0);
    begin(&mut g);
    assert!(g.on_battlefield(own));
    assert_eq!(g.actor(), Some(p));
    for id in [wrong, own] {
        let action = assign(&g, id);
        reject(&mut g, action);
    }
    let saved = g.snapshot();
    let mut indexed = g.clone();
    let choice = assign(&g, vehicle);
    let idx = g.legal_actions().iter().position(|a| *a == choice).unwrap();
    indexed.apply_index(p, g.revision(), idx).unwrap();
    act(&mut g, choice.clone());
    assert_eq!(indexed.snapshot(), g.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::ChooseOptional { accept: false });
    act(&mut g, choice);
    act(&mut g, protected.clone());
    assert_eq!(g.counter_count(vehicle, CounterKind::PlusOne), 0);
    act(&mut g, protected);
    assert_eq!(g.counter_count(vehicle, CounterKind::PlusOne), 2);
    assert_eq!(g.counter_count(opposing, CounterKind::PlusOne), 2);
}
