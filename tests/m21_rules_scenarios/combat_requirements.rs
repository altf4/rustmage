//! Live combat requirements and restrictions through declaration, taxes and rollback.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const PIRATE_REQUIREMENT: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CANT_BLOCK,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledCreaturesAttackEachCombat],
    }],
    ..CardRules::EMPTY
};
const FUROR_AURA: AuraSpec = AuraSpec {
    kinds: 1,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: 0,
            toughness: 0,
        },
        keywords: Keywords::NONE,
    },
};
const ENCHANTMENT_REQUIREMENT: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(FUROR_AURA),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::AttachmentStats(Stats {
                power: 2,
                toughness: 2,
            }),
            StaticAbilityFragment::AttachedCreatureAttacksEachCombat,
        ],
    }],
    extras: &CardExtras {
        aura: Some(FUROR_AURA),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PLAYER_ATTACK_TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackControllerTax {
            amount: 2,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
const LIMIT_WALKER_ATTACKS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SourcePlaneswalkerAttackLimit],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attackers(game: &mut Game, active: Player) {
    game.state.active = active;
    game.state.priority = active;
    game.begin_step(Step::BeginCombat);
    pass_pair(game);
    assert_eq!(game.state.pending, Pending::Attackers);
}

fn enchant(game: &mut Game, controller: Player, bearer: CardId) -> CardId {
    let aura = put(game, controller, "Ethereal Armor", Zone::Hand);
    cast(game, aura, Some(Target::Card(bearer)));
    settle(game);
    assert_eq!(
        game.state.objects[aura as usize].attached_to,
        Some(game.object_ref(bearer))
    );
    aura
}

#[test]
fn controlled_attack_requirement_tracks_control_phasing_and_current_creatures() {
    let _rules = fixture_rules::activate(&[(named("Goblin Tomb Raider"), &PIRATE_REQUIREMENT)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut root = scenario(player);
        let provider = put(&mut root, player, "Goblin Tomb Raider", Zone::Battlefield);
        let first = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
        let unable = put(&mut root, player, "Bear Cub", Zone::Battlefield);
        root.state.objects[unable as usize].tapped = true;
        let other = put(&mut root, opponent, "Grizzly Bears", Zone::Battlefield);
        attackers(&mut root, player);
        // This creature became available after the provider began applying.
        let late = put(&mut root, player, "Bear Cub", Zone::Battlefield);
        let exact = root.object_ref(provider);
        let checkpoint = root.snapshot();
        reject(&mut root, Action::FinishAttackers);

        let mut phased = root.clone();
        phased.phase_out_batch(&[provider]);
        assert_eq!(phased.object_view(provider).zone, Zone::PhasedOut);
        assert_eq!(phased.object_ref(provider), exact);
        assert!(phased.legal_actions().contains(&Action::FinishAttackers));
        phased.phase_in_for_untap(player);
        assert_eq!(phased.object_ref(provider), exact);
        reject(&mut phased, Action::FinishAttackers);

        let mut stolen = root.clone();
        stolen.change_controller(exact, opponent);
        assert!(stolen.legal_actions().contains(&Action::FinishAttackers));
        stolen.state.active = opponent;
        stolen.state.priority = opponent;
        assert!(stolen.attacks_each_combat(other));
        assert!(!stolen.attacks_each_combat(first));

        let mut silenced = root.clone();
        silenced.remove_abilities_exact(&[exact], exact, player, AnimationDuration::Permanent);
        act(&mut silenced, Action::FinishAttackers);

        let selection = Action::Attack { card: first };
        let index = root
            .legal_actions()
            .iter()
            .position(|a| *a == selection)
            .unwrap();
        let mut indexed = root.clone();
        indexed.apply_index(player, root.revision(), index).unwrap();
        act(&mut root, selection);
        assert_eq!(root.snapshot(), indexed.snapshot());
        for game in [&mut root, &mut indexed] {
            act(game, Action::Attack { card: provider });
            reject(game, Action::FinishAttackers);
            act(game, Action::Attack { card: late });
            act(game, Action::FinishAttackers);
            assert_eq!(game.state.attackers.len(), 3);
        }
        assert_eq!(root.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        reject(&mut indexed, Action::FinishAttackers);
    }
}

#[test]
fn the_aura_requires_its_exact_bearer_even_after_the_bearer_loses_abilities() {
    let _rules = fixture_rules::activate(&[(named("Ethereal Armor"), &ENCHANTMENT_REQUIREMENT)]);
    let defending = Player::P0;
    let active = defending.other();
    let mut game = scenario(defending);
    let bear = put(&mut game, active, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, active, "Grizzly Bears", Zone::Battlefield);
    let aura = enchant(&mut game, defending, bear);
    assert_eq!(game.stats(bear).power, 4);
    let exact_bear = game.object_ref(bear);
    let exact_aura = game.object_ref(aura);
    game.remove_abilities_exact(
        &[exact_bear],
        exact_aura,
        defending,
        AnimationDuration::Permanent,
    );
    attackers(&mut game, active);
    reject(&mut game, Action::FinishAttackers);
    let mut only_other = game.clone();
    act(&mut only_other, Action::Attack { card: other });
    reject(&mut only_other, Action::FinishAttackers);

    let mut transferred = game.clone();
    transferred.change_controller(exact_aura, active);
    reject(&mut transferred, Action::FinishAttackers);

    let mut silenced_aura = game.clone();
    silenced_aura.remove_abilities_exact(
        &[exact_aura],
        exact_bear,
        active,
        AnimationDuration::Permanent,
    );
    act(&mut silenced_aura, Action::FinishAttackers);

    let mut blinked = game.clone();
    blinked.move_object(bear, Zone::Exile);
    blinked.move_object(bear, Zone::Battlefield);
    assert_ne!(blinked.object_ref(bear), exact_bear);
    act(&mut blinked, Action::FinishAttackers);

    act(&mut game, Action::Attack { card: bear });
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn requirements_add_when_only_one_free_attack_fits_and_never_compel_a_tax() {
    let _rules = fixture_rules::activate(&[
        (named("Goblin Tomb Raider"), &PIRATE_REQUIREMENT),
        (named("Ethereal Armor"), &ENCHANTMENT_REQUIREMENT),
        (named("Swiftfoot Boots"), &PLAYER_ATTACK_TAX),
        (named("Ajani, Caller of the Pride"), &LIMIT_WALKER_ATTACKS),
    ]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(defender);
    let provider = put(&mut game, player, "Goblin Tomb Raider", Zone::Battlefield);
    game.state.objects[provider as usize].tapped = true;
    let stronger = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let weaker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    enchant(&mut game, defender, stronger);
    enchant(&mut game, defender, stronger);
    enchant(&mut game, defender, weaker);
    put(&mut game, defender, "Swiftfoot Boots", Zone::Battlefield);
    let walker = put(
        &mut game,
        defender,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    attackers(&mut game, player);
    reject(&mut game, Action::FinishAttackers);

    let walker_ref = game.object_ref(walker);
    let mut low_score = game.clone();
    act(
        &mut low_score,
        Action::AttackPlaneswalker {
            card: weaker,
            defender: walker_ref,
        },
    );
    reject(&mut low_score, Action::FinishAttackers);
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: stronger,
            defender: walker_ref,
        },
    );
    act(&mut game, Action::FinishAttackers);
    assert!(game.observe(player).attack_payment.is_none());

    act(&mut low_score, Action::CancelAttackDeclaration);
    low_score.move_object(walker, Zone::Graveyard);
    assert!(low_score.state.selected_attackers.is_empty());
    act(&mut low_score, Action::FinishAttackers);
    assert!(low_score.state.attackers.is_empty());
    assert!(low_score.observe(player).attack_payment.is_none());
}

const NONFLYING_RESTRICTION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ProhibitNonflyingBlocksThisTurn],
    ),
    ..CardRules::EMPTY
};
const GRANT_FLYING: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::FLYING,
        }],
    ),
    ..CardRules::EMPTY
};
const REMOVE_FLYING: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::RemoveKeywords {
            subject: Subject::Targets,
            keywords: Keywords::FLYING,
        }],
    ),
    ..CardRules::EMPTY
};
const REACH_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};

#[test]
fn blocking_uses_live_flying_and_the_global_restriction_expires_at_cleanup() {
    let _rules = fixture_rules::activate(&[
        (named("Shock"), &NONFLYING_RESTRICTION),
        (named("Opt"), &GRANT_FLYING),
        (named("Unsummon"), &REMOVE_FLYING),
        (named("Grizzly Bears"), &REACH_CREATURE),
    ]);
    let player = Player::P1;
    let defender = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let reach = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
    let grounded = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
    let gaining_flying = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
    let losing_flying = put(&mut game, defender, "Spectral Sailor", Zone::Battlefield);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert!(game.observe(defender).nonflying_cannot_block_this_turn);

    let late_flyer = put(&mut game, defender, "Healer's Hawk", Zone::Battlefield);
    let flight = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, flight, Some(Target::Card(gaining_flying)));
    settle(&mut game);
    let grounded_spell = put(&mut game, player, "Unsummon", Zone::Hand);
    cast(&mut game, grounded_spell, Some(Target::Card(losing_flying)));
    settle(&mut game);
    attackers(&mut game, player);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::Blockers);

    let block = |blocker| Action::Block { blocker, attacker };
    for blocker in [grounded, losing_flying, reach] {
        reject(&mut game, block(blocker));
    }
    assert!(game.legal_actions().contains(&block(late_flyer)));
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == block(gaining_flying))
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(defender, game.revision(), index)
        .unwrap();
    act(&mut game, block(gaining_flying));
    assert_eq!(game.snapshot(), indexed.snapshot());

    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::FinishBlockers);
    indexed.begin_step(Step::End);
    pass_pair(&mut indexed);
    assert!(!indexed.observe(defender).nonflying_cannot_block_this_turn);
    let next_attacker = put(&mut indexed, defender, "Hill Giant", Zone::Battlefield);
    let next_blocker = put(&mut indexed, player, "Bear Cub", Zone::Battlefield);
    attackers(&mut indexed, defender);
    act(
        &mut indexed,
        Action::Attack {
            card: next_attacker,
        },
    );
    act(&mut indexed, Action::FinishAttackers);
    pass_pair(&mut indexed);
    act(
        &mut indexed,
        Action::Block {
            attacker: next_attacker,
            blocker: next_blocker,
        },
    );
}
