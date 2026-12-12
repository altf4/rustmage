use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SACRIFICE_DEALER: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::PlayerDamaged {
        subject: DamageSubject::SourceOrEquippedCreature,
        combat_only: true,
        opponent_only: false,
        one_or_more: false,
    },
    targets: TargetPlan::NONE,
    program: &[
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::SacrificeCombatDamageDealer,
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                other: false,
                source_only: false,
                kinds: 0,
                nonland: false,
                subtype: None,
                artifact_enchantment_or_token: false,
                tokens: None,
            },
            amount: 1,
            optional_skip: Some(2),
        },
        Instruction::DiscardHand(PlayerSet::Controller),
        Instruction::Draw(PlayerSet::Controller, 3),
    ],
};
const BLOCKED: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::SourceOrEquippedCreatureBecomesBlocked,
    targets: TargetPlan::NONE,
    program: &[Instruction::EventObjectDamagePlayers(
        PlayerSet::EventPlayer,
        1,
    )],
};
const fn rules(effect: Effect, trigger: &'static [TriggeredAbility]) -> CardRules {
    CardRules {
        effect,
        triggers: trigger,
        ..CardRules::EMPTY
    }
}
const GEAR_HIT: CardRules = rules(Effect::Permanent, &[SACRIFICE_DEALER]);
const SELF_HIT: CardRules = rules(Effect::Creature(2, 2), &[SACRIFICE_DEALER]);
const GEAR_BLOCK: CardRules = rules(Effect::Permanent, &[BLOCKED]);
const SELF_BLOCK: CardRules = rules(Effect::Creature(2, 2), &[BLOCKED]);
const AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    triggers: &[SACRIFICE_DEALER, BLOCKED],
    ..CardRules::EMPTY
};
fn gear_card() -> Card {
    Card::from_name("Kor Halberd").unwrap()
}
fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn begin_attack(g: &mut Game, attacker: CardId, walker: Option<CardId>) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    if let Some(walker) = walker {
        let defender = g.object_ref(walker);
        act(
            g,
            Action::AttackPlaneswalker {
                card: attacker,
                defender,
            },
        );
    } else {
        act(g, Action::Attack { card: attacker });
    }
    act(g, Action::FinishAttackers);
    pass_pair(g);
    assert_eq!(g.state.pending, Pending::Blockers);
}
fn connected(g: &mut Game, attacker: CardId) {
    begin_attack(g, attacker, None);
    act(g, Action::FinishBlockers);
    for _ in 0..8 {
        if !g.state.stack.is_empty() {
            return;
        }
        act(g, Action::Pass);
    }
    panic!("combat damage trigger missing");
}
fn equip(g: &mut Game, equipment: CardId, recipient: CardId) {
    assert!(g.attach_equipment(g.object_ref(equipment), g.object_ref(recipient)));
}

#[test]
fn equipped_creature_text_tracks_the_creature_an_aura_is_attached_to() {
    let aura = Card::from_name("Combat Research").unwrap();
    let _fixture = fixture_rules::activate(&[(aura, &AURA)]);
    let player = Player::P0;
    let mut g = scenario(player);
    let attacker = put(&mut g, player, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, player.other(), "Hill Giant", Zone::Battlefield);
    let enchantment = spawn(&mut g, player, aura, Zone::Hand);
    cast(&mut g, enchantment, Some(Target::Card(attacker)));
    settle(&mut g);
    assert!(g.has_subtype(enchantment, "Aura"));
    assert!(!g.has_subtype(enchantment, "Equipment"));
    let mut blocked = g.clone();
    begin_attack(&mut blocked, attacker, None);
    act(&mut blocked, Action::Block { blocker, attacker });
    act(&mut blocked, Action::FinishBlockers);
    assert_eq!(blocked.state.stack.len(), 1);
    pass_pair(&mut blocked);
    assert_eq!(
        blocked.observe(player).players[player.other().index()].life,
        19
    );
    connected(&mut g, attacker);
    pass_pair(&mut g);
    let exact = g.object_ref(attacker);
    assert!(
        g.legal_actions()
            .contains(&Action::Sacrifice { object: exact })
    );
}

#[test]
fn optional_sacrifice_follows_the_exact_dealer_after_reequipping_and_preserves_control_legality() {
    let _fixture =
        fixture_rules::activate(&[(gear_card(), &GEAR_HIT), (Card::GrizzlyBears, &SELF_HIT)]);
    for from_gear in [true, false] {
        let player = Player::P0;
        let mut g = scenario(player);
        let dealer = put(
            &mut g,
            player,
            if from_gear {
                "Bear Cub"
            } else {
                "Grizzly Bears"
            },
            Zone::Battlefield,
        );
        let second = put(&mut g, player, "Hill Giant", Zone::Battlefield);
        let hand = put(&mut g, player, "Hill Giant", Zone::Hand);
        let gear = from_gear.then(|| put(&mut g, player, "Kor Halberd", Zone::Battlefield));
        if let Some(equipment) = gear {
            equip(&mut g, equipment, dealer);
        }
        connected(&mut g, dealer);
        if let Some(equipment) = gear {
            equip(&mut g, equipment, second);
        }
        let original = g.object_ref(dealer);
        let mut stolen = g.clone();
        stolen.change_controller(original, player.other());
        settle(&mut stolen);
        assert_eq!(stolen.object_view(hand).zone, Zone::Hand);
        assert!(stolen.on_battlefield(dealer));
        let mut blinked = g.clone();
        blinked.move_object(dealer, Zone::Hand);
        blinked.move_object(dealer, Zone::Battlefield);
        settle(&mut blinked);
        assert!(blinked.on_battlefield(dealer));
        assert_eq!(blinked.object_view(hand).zone, Zone::Hand);
        pass_pair(&mut g);
        let mut declined = g.clone();
        act(&mut declined, Action::DeclineEffectPayment);
        settle(&mut declined);
        assert_eq!(declined.object_view(hand).zone, Zone::Hand);
        let wrong = Action::Sacrifice {
            object: g.object_ref(second),
        };
        reject(&mut g, wrong);
        act(&mut g, Action::Sacrifice { object: original });
        act(&mut g, Action::Discard { card: hand });
        settle(&mut g);
        assert_eq!(g.object_view(dealer).zone, Zone::Graveyard);
        assert_eq!(g.object_view(hand).zone, Zone::Graveyard);
        assert_eq!(
            g.observe(player).players[player.index()].cards_drawn_this_turn,
            3
        );
        assert!(g.on_battlefield(second));
    }
}

#[test]
fn blocked_actor_deals_once_to_defending_player_with_departure_keywords_and_independent_controller()
{
    let _fixture = fixture_rules::activate(&[
        (gear_card(), &GEAR_BLOCK),
        (Card::GrizzlyBears, &SELF_BLOCK),
    ]);
    for from_gear in [true, false] {
        let player = Player::P1;
        let defending = player.other();
        let mut g = scenario(player);
        let attacker = put(
            &mut g,
            player,
            if from_gear {
                "Bear Cub"
            } else {
                "Grizzly Bears"
            },
            Zone::Battlefield,
        );
        let gear = from_gear.then(|| put(&mut g, defending, "Kor Halberd", Zone::Battlefield));
        if let Some(gear) = gear {
            equip(&mut g, gear, attacker);
        }
        let other = put(&mut g, player, "Hill Giant", Zone::Battlefield);
        let first = put(&mut g, defending, "Bear Cub", Zone::Battlefield);
        let second = put(&mut g, defending, "Hill Giant", Zone::Battlefield);
        let walker = put(
            &mut g,
            defending,
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        g.add_counter(walker, CounterKind::Loyalty, 5);
        begin_attack(&mut g, attacker, Some(walker));
        for blocker in [first, second] {
            act(&mut g, Action::Block { blocker, attacker });
        }
        act(&mut g, Action::FinishBlockers);
        assert_eq!(g.state.stack.len(), 1);
        assert_eq!(
            g.state.stack[0].controller,
            if from_gear { defending } else { player }
        );
        if let Some(gear) = gear {
            equip(&mut g, gear, other);
        }
        // Lifelink arrives after the block event and before the dealer leaves.
        g.grant_keyword_effects(&[attacker], g.object_ref(attacker), Keywords::LIFELINK);
        g.move_object(attacker, Zone::Graveyard);
        let life = g.observe(player).players[player.index()].life;
        settle(&mut g);
        assert_eq!(g.observe(player).players[player.index()].life, life + 1);
        assert_eq!(g.observe(defending).players[defending.index()].life, 19);
    }
}
