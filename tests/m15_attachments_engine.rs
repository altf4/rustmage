//! Costs imposed by Auras bind to an exact bearer and its controller.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const TAX: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttachedCombatDeclarationTax(3)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttachedActivationGenericIncrease(3)],
        },
    ],
    ..CardRules::EMPTY
};
const REQUIRED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::AttacksEachCombat,
            StaticAbilityFragment::BlocksEachCombat,
            StaticAbilityFragment::BlockAdditionalAttackers(Some(1)),
        ],
    }],
    ..CardRules::EMPTY
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const THREE: Mana = [0, 0, 0, 0, 0, 3];

fn aura() -> Card {
    Card::from_name("Pacifism").unwrap()
}

fn attach(game: &mut Game, controller: Player, id: CardId) -> CardId {
    let source = spawn(game, controller, aura(), Zone::Battlefield);
    game.state.objects[source as usize].attached_to = Some(game.object_ref(id));
    source
}

fn declare(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

#[test]
fn two_auras_tax_only_their_bearer_and_attacking_remains_optional() {
    let _rules = fixture_rules::activate(&[(aura(), &TAX), (Card::GrizzlyBears, &REQUIRED)]);
    let mut game = scenario(P);
    let creature = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let free = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let first = spawn(&mut game, P, aura(), Zone::Hand);
    cast(&mut game, first, Some(Target::Card(creature)));
    settle(&mut game);
    let second = attach(&mut game, Q, creature);
    declare(&mut game);
    game.state.players[P.index()].mana = THREE;
    let attack = Action::Attack { card: creature };
    reject(&mut game, attack.clone());
    assert!(game.legal_actions().contains(&Action::FinishAttackers));
    let mut both = game.clone();
    both.state.players[P.index()].mana[5] = 6;
    act(&mut both, attack.clone());
    act(&mut both, Action::FinishAttackers);
    assert_eq!(both.observe(P).attack_payment.unwrap().generic, 6);
    game.move_object(first, Zone::Graveyard);
    let mut no_tax = game.clone();
    no_tax.move_object(second, Zone::Exile);
    reject(&mut no_tax, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: free });
    act(&mut game, attack);
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.observe(P).attack_payment.unwrap().generic, 3);
    reject(&mut game, Action::PayAttackCost { payment: [0; 6] });
    act(&mut game, Action::PayAttackCost { payment: THREE });
    assert_eq!(game.state.attackers.len(), 2);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn one_blocker_pays_once_for_several_attackers_and_a_second_bearer_pays_separately() {
    let _rules = fixture_rules::activate(&[(aura(), &TAX), (Card::GrizzlyBears, &REQUIRED)]);
    let mut game = scenario(P);
    let blocker = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Battlefield);
    let plain = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    attach(&mut game, P, blocker);
    attach(&mut game, P, plain);
    let first = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    declare(&mut game);
    for card in [first, second] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    game.state.players[Q.index()].mana = THREE;
    assert!(game.legal_actions().contains(&Action::FinishBlockers));
    for attacker in [first, second] {
        act(&mut game, Action::Block { blocker, attacker });
    }
    let additional = Action::Block {
        blocker: plain,
        attacker: first,
    };
    reject(&mut game, additional.clone());
    let mut both = game.clone();
    both.state.players[Q.index()].mana[5] = 6;
    act(&mut both, additional);
    act(&mut both, Action::FinishBlockers);
    assert_eq!(both.observe(Q).block_payment.unwrap().generic, 6);
    let declaration = game.snapshot();
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.observe(Q).block_payment.unwrap().generic, 3);
    let mut cancelled = game.clone();
    act(&mut cancelled, Action::AbortBlockPayment);
    assert_eq!(cancelled.snapshot(), declaration);
    act(&mut game, Action::PayBlockCost { payment: THREE });
    assert_eq!(
        game.state.blocks.as_slice(),
        &[(blocker, first), (blocker, second)]
    );
}

#[test]
fn an_activation_tax_covers_intrinsic_and_granted_mana_in_live_and_payment_worlds() {
    let _rules = fixture_rules::activate(&[(aura(), &TAX)]);
    let mut game = scenario(Q);
    let elf = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
    let source = attach(&mut game, P, elf);
    let spell = put(&mut game, Q, "Llanowar Elves", Zone::Hand);
    game.state.players[Q.index()].mana = [0; 6];
    reject(&mut game, Action::TapMana { card: elf });
    reject(&mut game, Action::AnnounceCast { card: spell });
    let goal = FundingGoal {
        actor: Q,
        required: [0, 0, 0, 0, 1, 0],
        generic: 0,
        reserve: None,
        source: None,
    };
    assert_eq!(
        FundingState::from_game(&game, &goal).named_activation_generic_increase(elf),
        3
    );
    game.state.players[Q.index()].mana = THREE;
    let mut paid = game.clone();
    choose(
        &mut paid,
        |action| matches!(action, Action::AnnounceMana { card, .. } if *card == elf),
    );
    assert_eq!(paid.mana_payment_domain().unwrap().generic, 3);
    pay(&mut paid);
    assert_eq!(paid.state.players[Q.index()].mana, [0, 0, 0, 0, 1, 0]);
    cast(&mut paid, spell, None);

    let grant = put(&mut game, Q, "Cryptolith Rite", Zone::Battlefield);
    let grantor = game.object_ref(grant);
    let production = [1, 0, 0, 0, 0, 0];
    reject(
        &mut game,
        Action::TapGrantedMana {
            card: elf,
            grantor,
            production,
        },
    );
    act(
        &mut game,
        Action::AnnounceGrantedMana {
            card: elf,
            grantor,
            production,
        },
    );
    let mut fork = game.clone();
    game.move_object(source, Zone::Graveyard);
    for branch in [&mut game, &mut fork] {
        assert_eq!(branch.mana_payment_domain().unwrap().generic, 3);
        pay(branch);
        assert_eq!(branch.state.players[Q.index()].mana, production);
        assert!(branch.object_view(elf).tapped);
    }
}

#[test]
fn activation_costs_follow_the_attachment_and_do_not_tax_the_trigger() {
    const CREATURE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[Instruction::gain_life(2)],
        )],
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksDefendingPlayer,
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(aura(), &TAX), (Card::GrizzlyBears, &CREATURE)]);
    let mut game = scenario(P);
    let bearer = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let other = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let source = attach(&mut game, Q, bearer);
    let activate = |card| Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    game.state.players[P.index()].mana = [0; 6];
    reject(&mut game, activate(bearer));
    act(&mut game.clone(), activate(other));
    game.state.players[P.index()].mana = THREE;
    let mut branch = game.clone();
    act(&mut branch, activate(bearer));
    assert_eq!(branch.mana_payment_domain().unwrap().generic, 3);
    pay(&mut branch);
    settle(&mut branch);
    assert_eq!(branch.state.players[P.index()].life, 22);
    game.state.objects[source as usize].attached_to = Some(game.object_ref(other));
    assert_eq!(game.named_activation_generic_increase(bearer), 0);
    assert_eq!(game.named_activation_generic_increase(other), 3);
    declare(&mut game);
    act(&mut game, Action::Attack { card: other });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::PayAttackCost { payment: THREE });
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.players[P.index()].life, 21);
}

#[test]
fn attachment_costs_share_one_provider_pass_across_bearers() {
    let _rules = fixture_rules::activate(&[(aura(), &TAX)]);
    for width in [40, 171] {
        let mut game = scenario(P);
        let targets: Vec<_> = (0..width)
            .map(|_| {
                let id = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
                attach(&mut game, P, id);
                id
            })
            .collect();
        Game::limit_next_legality_check(50 * game.state.objects.len());
        game.check_work(|| {
            ability_evaluation::during_visit(&game, || {
                let _ = game.block_taxes();
                for id in targets {
                    assert_eq!(game.named_activation_generic_increase(id), 3);
                    assert_eq!(game.source_declaration_tax(id), 3);
                }
            });
        })
        .expect("costs should not rescan attachments for each bearer");
    }
}
