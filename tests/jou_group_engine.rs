//! Simultaneous effects on one group of legal targets.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const fn group(program: &'static [Instruction]) -> CardRules {
    CardRules {
        effect: Effect::Spell(TargetPlan::up_to(usize::MAX, TargetRule::CREATURE), program),
        ..CardRules::EMPTY
    }
}
const EXILE: CardRules = group(&[Instruction::ExileTargetsAndAttachedAuras]);
const RETURN: CardRules = group(&[Instruction::ReturnTargetAndAttachedAurasToHand]);
const REPLACE: CardRules = group(&[
    Instruction::ExileTargetsRememberControllers,
    Instruction::CreateTokensForRememberedControllers(Card::DrakeToken),
]);
const TAKE: CardRules = group(&[Instruction::TakeTargetsUntilEndTurn]);
const COPY: CardRules = group(&[
    Instruction::ChooseObjects {
        kind: EffectChoiceKind::RememberAnyPermanents,
        players: PlayerSet::Controller,
        filter: SacrificeFilter::CREATURE,
        amount: AmountValue::Fixed(1),
        optional_skip: None,
    },
    Instruction::CopyTargetsFromRememberedPermanentUntilEndTurn,
]);
fn spell() -> Card {
    Card::from_name("Opt").unwrap()
}
fn cast_group(g: &mut Game, creatures: &[CardId]) {
    let spell = spawn(g, P, spell(), Zone::Hand);
    let targets = creatures
        .iter()
        .map(|&id| Target::Card(id))
        .collect::<Vec<_>>();
    announce(g, spell, &targets);
}
fn attach(g: &mut Game, owner: Player, recipient: CardId) -> CardId {
    let aura = put(g, owner, "Pacifism", Zone::Battlefield);
    g.state.objects[aura as usize].attached_to = Some(g.object_ref(recipient));
    aura
}
fn cleanup(g: &mut Game) {
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
}
#[test]
fn moves_use_only_surviving_target_incarnations_and_their_current_auras() {
    for (rules, destination) in [(&EXILE, Zone::Exile), (&RETURN, Zone::Hand)] {
        let _scope = fixture_rules::activate(&[(spell(), rules)]);
        let mut g = scenario(P);
        let first = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let second = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let lost = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let idle = put(&mut g, P, "Air Elemental", Zone::Battlefield);
        let foreign = attach(&mut g, Q, first);
        let own = attach(&mut g, P, second);
        let moved = attach(&mut g, Q, second);
        let bow = put(&mut g, Q, "Short Bow", Zone::Battlefield);
        assert!(g.attach_equipment(g.object_ref(bow), g.object_ref(second)));
        cast_group(&mut g, &[second, lost, first]);
        g.state.objects[moved as usize].attached_to = Some(g.object_ref(idle));
        g.move_object(lost, Zone::Hand);
        g.move_object(lost, Zone::Battlefield);
        let fresh = attach(&mut g, P, lost);
        let later = attach(&mut g, Q, first);
        settle(&mut g);
        for id in [first, second, foreign, own, later] {
            assert_eq!(g.object_view(id).zone, destination);
        }
        for id in [lost, idle, moved, bow, fresh] {
            assert!(g.on_battlefield(id));
        }
        assert_eq!(g.state.objects[bow as usize].attached_to, None);
    }
}
#[test]
fn exiling_creatures_awards_tokens_to_the_pre_move_controllers_only_for_actual_exiles() {
    let _scope = fixture_rules::activate(&[(spell(), &REPLACE)]);
    let mut g = scenario(P);
    let stolen = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), P);
    let remaining = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let prevented = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    cast_group(&mut g, &[prevented, remaining, stolen]);
    with_prevented_zone_move(g.object_ref(prevented), || settle(&mut g));
    assert!(g.on_battlefield(prevented));
    for id in [stolen, remaining] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    for player in [P, Q] {
        assert_eq!(g.controlled_token_ids(player).count(), 1);
    }
}
#[test]
fn temporary_control_untaps_and_grants_haste_even_to_an_existing_ally() {
    let _scope = fixture_rules::activate(&[(spell(), &TAKE)]);
    let mut g = scenario(P);
    let first = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let third = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    for card in [first, second, third] {
        g.state.objects[card as usize].tapped = true;
    }
    cast_group(&mut g, &[second, first, third]);
    settle(&mut g);
    for id in [first, second, third] {
        assert_eq!(g.object_view(id).controller, P);
        assert!(!g.object_view(id).tapped);
        assert!(g.keywords(id).contains(Keywords::HASTE));
    }
    cleanup(&mut g);
    for (id, owner) in [(first, P), (second, Q), (third, Q)] {
        assert_eq!(g.object_view(id).controller, owner);
        assert!(!g.keywords(id).contains(Keywords::HASTE));
    }
}
#[test]
fn one_untargeted_recipe_is_applied_to_each_surviving_creature_without_entering() {
    let _scope = fixture_rules::activate(&[(spell(), &COPY)]);
    let mut g = scenario(P);
    let first = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let excluded = put(&mut g, Q, "Forest", Zone::Battlefield);
    let model = put(&mut g, Q, "Slippery Bogle", Zone::Battlefield);
    g.state.objects[first as usize].counters.plus_one = 1;
    let before = g.object_ref(first);
    cast_group(&mut g, &[second, first]);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let choose = |id| Action::ChooseEffectObject {
        object: g.object_ref(id),
    };
    let (illegal, action, own) = (choose(excluded), choose(model), choose(second));
    reject(&mut g, illegal);
    let mut other = g.clone();
    act(&mut other, own);
    settle(&mut other);
    assert_eq!(stats(&other, first), (4, 4));
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut restored = scenario(Q);
    restored.restore(&g.snapshot()).unwrap();
    restored.apply_index(P, restored.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(restored.snapshot(), g.snapshot());
    settle(&mut g);
    assert_eq!(before, g.object_ref(first));
    assert_eq!(stats(&g, first), (2, 2));
    assert_eq!(stats(&g, second), (1, 1));
    for id in [first, second] {
        assert!(g.keywords(id).contains(Keywords::HEXPROOF));
    }
    cleanup(&mut g);
    assert_eq!(stats(&g, first), (3, 3));
    assert_eq!(stats(&g, second), (3, 3));
    assert!(!g.keywords(first).contains(Keywords::HEXPROOF));
}
